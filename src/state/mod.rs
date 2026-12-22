//! Reactive NSH application state (`CineState`) and mpv command/event bridge.

mod events;
mod models;

use std::time::Duration;

use nsh_core::{
    JsonValue,
    desktop::{WindowFrame, WindowMode},
    element::desktop::{WindowRef, current_window, display, displays},
    file_dialog::{FileFilter, OpenDialog, SaveDialog},
    prelude::*,
};
use serde_json::json;

pub use self::models::{
    ActiveModal, ActivePopover, ChapterInfo, EditionInfo, PlaylistItem, TrackInfo, VideoOptions,
    match_aspect_override, match_crop_string,
};
use self::models::format_compact_speed;
use crate::{
    config::{
        APP_NAME, ASPECT_LABELS, ASPECT_RATIOS, AUDIO_EXTS, CinePaths, CineSettings,
        HistoryDayGroup, LoopMode, PLAYLIST_EXTS, SUB_EXTS, VIDEO_EXTS, clear_watch_history,
        is_subtitle_file, load_watch_history, remove_watch_history_entry, strip_file_uri,
    },
    i18n,
};

/// Central `Copy` reactive state handle shared across all Cine NSH views and dialogs.
#[derive(Clone, Copy)]
pub struct CineState {
    pub mpv_ref: ElementRef,
    pub paths: Stored<CinePaths>,
    pub win_ref: Stored<WindowRef>,
    pub lang: Signal<&'static str>,

    // Playback
    pub idle: Signal<bool>,
    pub paused: Signal<bool>,
    pub eof: Signal<bool>,
    pub loading: Signal<bool>,
    pub buffering: Signal<bool>,
    pub time_pos: Signal<f64>,
    pub duration: Signal<f64>,
    pub volume: Signal<f64>,
    pub muted: Signal<bool>,
    pub speed: Signal<f64>,
    pub show_remaining: Signal<bool>,
    pub is_audio_only: Signal<bool>,
    pub seeking_drag: Signal<bool>,

    // Current media
    pub title: Signal<String>,
    pub filename: Signal<String>,
    pub path: Signal<String>,
    pub video_w: Signal<i64>,
    pub video_h: Signal<i64>,
    pub video_dwidth: Signal<i64>,
    pub video_dheight: Signal<i64>,
    pub video_rotate: Signal<i64>,
    pub is_local_media: Signal<bool>,

    // Tracks, chapters & editions
    pub tracks: Signal<Vec<TrackInfo>>,
    pub selected_vid: Signal<String>,
    pub selected_aid: Signal<String>,
    pub selected_sid: Signal<String>,
    pub selected_secondary_sid: Signal<String>,
    pub sub_visible: Signal<bool>,
    pub chapters: Signal<Vec<ChapterInfo>>,
    pub current_chapter: Signal<i64>,
    pub editions: Signal<Vec<EditionInfo>>,
    pub current_edition: Signal<i64>,

    // Playlist & loop
    pub playlist: Signal<Vec<PlaylistItem>>,
    pub playlist_pos: Signal<i64>,
    pub playlist_count: Signal<i64>,
    pub shuffle: Signal<bool>,
    pub loop_mode: Signal<LoopMode>,
    pub loop_file_on: Signal<bool>,
    pub loop_playlist_on: Signal<bool>,
    pub ab_loop_a: Signal<bool>,
    pub ab_loop_b: Signal<bool>,
    pub ab_loop_a_time: Signal<Option<f64>>,
    pub ab_loop_b_time: Signal<Option<f64>>,

    // Video options
    pub options: Signal<VideoOptions>,

    // UI chrome & interaction
    pub osd_visible: Signal<bool>,
    pub osd_hovered: Signal<bool>,
    pub osd_hide_seq: Signal<u64>,
    pub native_menu_mounted: Signal<bool>,
    pub last_mouse_pos: Signal<Option<(f32, f32)>>,
    pub fullscreen: Signal<bool>,
    pub window_inactive: Signal<bool>,
    pub active_popover: Signal<ActivePopover>,
    pub active_modal: Signal<ActiveModal>,
    pub drag_hover: Signal<bool>,
    pub center_badge: Signal<Option<String>>,
    pub center_badge_seq: Signal<u64>,
    pub click_delay_seq: Signal<u64>,
    pub speed_hold_active: Signal<bool>,
    pub speed_hold_prev: Signal<f64>,
    pub speed_hold_seq: Signal<u64>,

    // Seek bar hover tooltip & thumbnail preview
    pub seek_hover_ratio: Signal<Option<f64>>,
    pub seek_hover_time: Signal<f64>,
    pub seek_bar_width: Signal<f32>,
    pub seek_drag_was_playing: Signal<bool>,

    // Settings & History
    pub settings: Signal<CineSettings>,
    pub volume_save_seq: Signal<u64>,
    pub history_groups: Signal<Vec<HistoryDayGroup>>,
    pub history_clear_confirm: Signal<bool>,
    pub history_row_menu: Signal<Option<(String, i64)>>,

    // Shortcuts dialog search & filter
    pub shortcuts_search: Signal<String>,
    pub shortcuts_section: Signal<Option<&'static str>>,

    // Playlist Sheet UI
    pub playlist_search: Signal<String>,
    pub playlist_search_open: Signal<bool>,
    pub playlist_add_menu_open: Signal<bool>,
    pub playlist_row_menu: Signal<Option<usize>>,
    pub playlist_drag_from: Signal<Option<usize>>,
    pub playlist_drag_over: Signal<Option<usize>>,
}

impl CineState {
    pub fn new() -> Self {
        Self::new_with_paths(CinePaths::resolve())
    }

    pub fn new_with_paths(paths: CinePaths) -> Self {
        let initial_settings = CineSettings::load(&paths);
        let initial_vol = initial_settings.volume as f64;
        let initial_loop = initial_settings.loop_state;
        let initial_remaining = initial_settings.show_remaining;
        let win = current_window();
        let initial_lang = i18n::resolve_lang_from_nsh(locale_settings(), locale());
        let lang = signal(initial_lang);
        install_longbridge_translator(initial_lang);
        effect(move || {
            let resolved = i18n::resolve_lang_from_nsh(locale_settings(), locale());
            if lang.get_untracked() != resolved {
                lang.set(resolved);
                install_longbridge_translator(resolved);
            }
        });

        Self {
            mpv_ref: element_ref(),
            paths: stored(paths),
            win_ref: stored(win),
            lang,

            idle: signal(true),
            paused: signal(false),
            eof: signal(false),
            loading: signal(false),
            buffering: signal(false),
            time_pos: signal(0.0),
            duration: signal(0.0),
            volume: signal(initial_vol),
            muted: signal(false),
            speed: signal(1.0),
            show_remaining: signal(initial_remaining),
            is_audio_only: signal(false),
            seeking_drag: signal(false),

            title: signal(APP_NAME.to_owned()),
            filename: signal(String::new()),
            path: signal(String::new()),
            video_w: signal(0),
            video_h: signal(0),
            video_dwidth: signal(0),
            video_dheight: signal(0),
            video_rotate: signal(0),
            is_local_media: signal(true),

            tracks: signal(Vec::new()),
            selected_vid: signal("auto".to_owned()),
            selected_aid: signal("auto".to_owned()),
            selected_sid: signal("auto".to_owned()),
            selected_secondary_sid: signal("no".to_owned()),
            sub_visible: signal(true),
            chapters: signal(Vec::new()),
            current_chapter: signal(-1),
            editions: signal(Vec::new()),
            current_edition: signal(-1),

            playlist: signal(Vec::new()),
            playlist_pos: signal(-1),
            playlist_count: signal(0),
            shuffle: signal(false),
            loop_mode: signal(initial_loop),
            loop_file_on: signal(initial_loop == LoopMode::File),
            loop_playlist_on: signal(initial_loop == LoopMode::Playlist),
            ab_loop_a: signal(false),
            ab_loop_b: signal(false),
            ab_loop_a_time: signal(None),
            ab_loop_b_time: signal(None),

            options: signal(VideoOptions::default()),

            osd_visible: signal(true),
            osd_hovered: signal(false),
            osd_hide_seq: signal(0),
            native_menu_mounted: signal(false),
            last_mouse_pos: signal(None),
            fullscreen: signal(false),
            window_inactive: signal(false),
            active_popover: signal(ActivePopover::None),
            active_modal: signal(ActiveModal::None),
            drag_hover: signal(false),
            center_badge: signal(None),
            center_badge_seq: signal(0),
            click_delay_seq: signal(0),
            speed_hold_active: signal(false),
            speed_hold_prev: signal(1.0),
            speed_hold_seq: signal(0),

            seek_hover_ratio: signal(None),
            seek_hover_time: signal(0.0),
            seek_bar_width: signal(760.0),
            seek_drag_was_playing: signal(false),

            settings: signal(initial_settings),
            volume_save_seq: signal(0),
            history_groups: signal(Vec::new()),
            history_clear_confirm: signal(false),
            history_row_menu: signal(None),

            shortcuts_search: signal(String::new()),
            shortcuts_section: signal(None),

            playlist_search: signal(String::new()),
            playlist_search_open: signal(false),
            playlist_add_menu_open: signal(false),
            playlist_row_menu: signal(None),
            playlist_drag_from: signal(None),
            playlist_drag_over: signal(None),
        }
    }

    pub fn t(&self, msgid: &str) -> String {
        i18n::translate(self.lang.get(), msgid)
    }

    pub fn t_now(&self, msgid: &str) -> String {
        i18n::translate(self.lang.get_untracked(), msgid)
    }

    pub fn tn_count(&self, singular: &str, plural: &str, n: usize) -> String {
        i18n::format_count(self.lang.get(), singular, plural, n)
    }

    pub fn send_mpv(&self, name: &str, args: JsonValue) {
        self.mpv_ref.command(name, args);
    }

    pub fn show_toast(&self, msg: impl Into<String>) {
        nsh_longbridge::toast(msg.into())
            .duration(Some(Duration::from_millis(2400)))
            .show();
    }

    pub fn flash_center_badge(&self, icon: impl Into<String>) {
        if self.idle.get_untracked() {
            return;
        }
        let next = self.center_badge_seq.get_untracked().wrapping_add(1);
        self.center_badge_seq.set(next);
        self.center_badge.set(Some(icon.into()));
        let state = *self;
        drop(set_timeout(Duration::from_millis(385), move || {
            if state.center_badge_seq.get_untracked() == next {
                state.center_badge.set(None);
            }
        }));
    }

    /// Deduplicates Wayland/GTK4 synthetic motion events at unchanged coordinates
    /// and clears stale OSD hover state when the cursor is inside the central video area.
    pub fn on_pointer_moved(&self, x: f32, y: f32, win_h: f32) {
        if self.idle.get_untracked() || self.speed_hold_active.get_untracked() {
            return;
        }
        if let Some((lx, ly)) = self.last_mouse_pos.get_untracked()
            && (x - lx).abs() < 1.0
            && (y - ly).abs() < 1.0
        {
            return;
        }
        self.last_mouse_pos.set(Some((x, y)));
        if y > 52.0 && y < (win_h - 156.0).max(52.0) {
            self.osd_hovered.set(false);
        }
        self.bump_osd();
    }

    pub fn bump_osd(&self) {
        self.osd_visible.set(true);
        self.send_mpv("set_cursor_hidden", json!({ "hidden": false }));
        let next = self.osd_hide_seq.get_untracked().wrapping_add(1);
        self.osd_hide_seq.set(next);
        let state = *self;
        drop(set_timeout(Duration::from_millis(2000), move || {
            if state.osd_hide_seq.get_untracked() != next {
                return;
            }
            if !state.idle.get_untracked()
                && !state.osd_hovered.get_untracked()
                && state.active_popover.get_untracked() == ActivePopover::None
                && state.active_modal.get_untracked() == ActiveModal::None
                && !state.seeking_drag.get_untracked()
            {
                state.osd_hovered.set(false);
                state.osd_visible.set(false);
                state.seek_hover_ratio.set(None);
                if state.fullscreen.get_untracked() {
                    state.send_mpv("set_cursor_hidden", json!({ "hidden": true }));
                }
            }
        }));
    }

    pub fn video_track_count(&self) -> usize {
        self.tracks
            .get()
            .iter()
            .filter(|t| t.track_type == "video" && !t.albumart)
            .count()
    }

    pub fn has_chapters_or_editions(&self) -> bool {
        !self.chapters.get().is_empty() || self.editions.get().len() > 1
    }

    pub fn spawn_new_window(&self) {
        self.close_popups();
        if let Ok(exe) = std::env::current_exe() {
            let _ = std::process::Command::new(exe).spawn();
        }
    }

    pub fn quit_window(&self) {
        self.send_mpv("quit_window", json!({ "save_watch_later": false }));
    }

    /// Cancels any pending single-click pause timer (e.g. on double-click fullscreen).
    pub fn cancel_delayed_click_pause(&self) {
        let next = self.click_delay_seq.get_untracked().wrapping_add(1);
        self.click_delay_seq.set(next);
    }

    /// Schedules single-click play/pause delayed by 300ms (`input-doubleclick-time`)
    /// so double-clicking to toggle fullscreen does not toggle pause twice.
    pub fn schedule_delayed_click_pause(&self) {
        let next = self.click_delay_seq.get_untracked().wrapping_add(1);
        self.click_delay_seq.set(next);
        let state = *self;
        drop(set_timeout(Duration::from_millis(300), move || {
            if state.click_delay_seq.get_untracked() == next
                && !state.speed_hold_active.get_untracked()
            {
                state.toggle_pause();
            }
        }));
    }

    /// Starts press-and-hold 2x speed boost.
    pub fn begin_speed_hold(&self) {
        if self.idle.get_untracked() || self.speed_hold_active.get_untracked() {
            return;
        }
        let seq = self.speed_hold_seq.get_untracked().wrapping_add(1);
        self.speed_hold_seq.set(seq);
        let state = *self;
        drop(set_timeout(Duration::from_millis(500), move || {
            if state.speed_hold_seq.get_untracked() != seq
                || state.idle.get_untracked()
                || state.active_modal.get_untracked() != ActiveModal::None
                || state.active_popover.get_untracked() != ActivePopover::None
            {
                return;
            }
            let prev = state.speed.get_untracked();
            let boosted = (prev * 2.0).min(10.0);
            state.speed_hold_prev.set(prev);
            state.speed_hold_active.set(true);
            state.cancel_delayed_click_pause();
            state.send_mpv("set_pause", json!({ "paused": false }));
            state.set_speed(boosted);
            state.send_mpv(
                "show_text",
                json!({ "text": format!("{}x >>", format_compact_speed(boosted)), "duration_ms": 100_000_000 }),
            );
        }));
    }

    /// Ends press-and-hold 2x speed boost and restores previous playback speed.
    pub fn end_speed_hold(&self) -> bool {
        let next = self.speed_hold_seq.get_untracked().wrapping_add(1);
        self.speed_hold_seq.set(next);
        if !self.speed_hold_active.get_untracked() {
            return false;
        }
        self.speed_hold_active.set(false);
        let prev = self.speed_hold_prev.get_untracked();
        self.set_speed(prev);
        self.send_mpv(
            "show_text",
            json!({ "text": format!("{}x", format_compact_speed(prev)) }),
        );
        true
    }

    pub fn chapter_title_at(&self, time_secs: f64) -> Option<(String, f64)> {
        let chapters = self.chapters.get_untracked();
        let mut found: Option<(String, f64)> = None;
        for ch in chapters {
            if ch.time <= time_secs {
                found = Some((ch.title, ch.time));
            } else {
                break;
            }
        }
        found
    }

    pub fn thumb_dimensions(&self) -> (f32, f32) {
        let vw = self.video_w.get().max(0) as f32;
        let vh = self.video_h.get().max(0) as f32;
        let (w, h) = if vw > 0.0 && vh > 0.0 {
            (vw, vh)
        } else {
            (1280.0, 720.0)
        };
        if w >= h {
            let tw = 200.0_f32;
            let th = ((h / w) * tw).round();
            if (th - tw).abs() < 1.0 {
                (168.0, 168.0)
            } else {
                (tw, th.max(60.0))
            }
        } else {
            let th = 168.0_f32;
            let tw = ((w / h) * th).round().max(60.0);
            (tw, th)
        }
    }

    pub fn close_popups(&self) {
        let had_any = self.active_popover.get_untracked() != ActivePopover::None;
        self.active_popover.set(ActivePopover::None);
        if had_any && !self.idle.get_untracked() {
            self.bump_osd();
        }
    }

    pub fn toggle_popover(&self, pop: ActivePopover) {
        let cur = self.active_popover.get_untracked();
        if cur == pop {
            self.active_popover.set(ActivePopover::None);
            if !self.idle.get_untracked() {
                self.bump_osd();
            }
        } else {
            if pop == ActivePopover::Options {
                self.send_mpv("refresh_options", json!({}));
            }
            self.active_popover.set(pop);
            self.osd_visible.set(true);
        }
    }

    pub fn open_modal(&self, modal: ActiveModal) {
        self.close_popups();
        batch(|| {
            self.history_clear_confirm.set(false);
            self.history_row_menu.set(None);
            if modal == ActiveModal::Shortcuts {
                self.shortcuts_search.set(String::new());
                self.shortcuts_section.set(None);
            }
            if modal == ActiveModal::Playlist {
                self.playlist_search.set(String::new());
                self.playlist_search_open.set(false);
                self.playlist_add_menu_open.set(false);
                self.playlist_row_menu.set(None);
                self.playlist_drag_from.set(None);
                self.playlist_drag_over.set(None);
            }
            self.active_modal.set(modal);
        });
        if modal == ActiveModal::History {
            self.reload_history();
        }
        if modal == ActiveModal::Playlist {
            self.send_mpv("refresh_playlist", json!({}));
        }
    }

    pub fn toggle_playlist_modal(&self) {
        if self.active_modal.get_untracked() == ActiveModal::Playlist {
            self.close_modal();
        } else if !self.idle.get_untracked() || !self.playlist.get_untracked().is_empty() {
            self.open_modal(ActiveModal::Playlist);
        }
    }

    pub fn toggle_playlist_search(&self) {
        self.playlist_add_menu_open.set(false);
        self.playlist_row_menu.set(None);
        let next = !self.playlist_search_open.get_untracked();
        self.playlist_search_open.set(next);
        if !next {
            self.playlist_search.set(String::new());
        }
    }

    pub fn close_modal(&self) {
        let had_modal = self.active_modal.get_untracked() != ActiveModal::None;
        batch(|| {
            self.playlist_add_menu_open.set(false);
            self.playlist_row_menu.set(None);
            self.playlist_drag_from.set(None);
            self.playlist_drag_over.set(None);
            self.active_modal.set(ActiveModal::None);
        });
        if had_modal && !self.idle.get_untracked() {
            self.osd_hovered.set(false);
            self.bump_osd();
        }
    }

    // --- Playback Actions -----------------------------------------------------------------

    pub fn toggle_pause(&self) {
        if self.idle.get_untracked() {
            return;
        }
        let will_pause = !self.paused.get_untracked();
        self.send_mpv("cycle_pause", json!({}));
        self.flash_center_badge(if will_pause { "pause" } else { "play" });
        self.bump_osd();
    }

    pub fn seek_relative(&self, delta: f64) {
        if self.idle.get_untracked() {
            return;
        }
        self.send_mpv("seek", json!({ "seconds": delta, "mode": "relative" }));
        self.bump_osd();
    }

    pub fn seek_absolute(&self, secs: f64) {
        if self.idle.get_untracked() {
            return;
        }
        self.time_pos.set(secs);
        self.send_mpv("seek", json!({ "seconds": secs, "mode": "absolute" }));
    }

    pub fn set_volume(&self, vol: f64) {
        let clamped = vol.clamp(0.0, 150.0);
        self.volume.set(clamped);
        let show_osd = self.active_popover.get_untracked() == ActivePopover::Volume;
        self.send_mpv(
            "set_volume",
            json!({ "volume": clamped, "show_osd": show_osd }),
        );
        self.settings.update(|s| s.volume = clamped.round() as i32);
        let next_seq = self.volume_save_seq.get_untracked().wrapping_add(1);
        self.volume_save_seq.set(next_seq);
        let state = *self;
        drop(set_timeout(Duration::from_millis(300), move || {
            if state.volume_save_seq.get_untracked() == next_seq {
                state.persist_settings_only();
            }
        }));
    }

    /// Immediately persists `settings.json` without re-sending `apply_settings` to libmpv.
    pub fn persist_settings_only(&self) {
        let updated = self.settings.get_untracked();
        self.paths.with(|p| updated.save(p));
    }

    pub fn add_volume(&self, delta: f64) {
        let next = (self.volume.get_untracked() + delta).clamp(0.0, 150.0);
        self.set_volume(next);
        self.send_mpv(
            "show_text",
            json!({ "text": format!("{}: {}%", self.t_now("Volume"), next.round() as i32) }),
        );
    }

    pub fn toggle_mute(&self) {
        let will_mute = !self.muted.get_untracked();
        self.send_mpv("toggle_mute", json!({}));
        self.flash_center_badge(if will_mute { "mute" } else { "volume" });
    }

    pub fn can_go_prev(&self) -> bool {
        let count = self.playlist_count.get();
        let pos = self.playlist_pos.get();
        let has_multiple = count > 1;
        let loop_list_on = self.loop_mode.get() == LoopMode::Playlist && has_multiple;
        loop_list_on || (has_multiple && pos > 0)
    }

    pub fn can_go_next(&self) -> bool {
        let count = self.playlist_count.get();
        let pos = self.playlist_pos.get();
        let has_multiple = count > 1;
        let loop_list_on = self.loop_mode.get() == LoopMode::Playlist && has_multiple;
        loop_list_on || (has_multiple && pos >= 0 && pos < count - 1)
    }

    pub fn playlist_prev(&self) {
        if self.can_go_prev() {
            self.send_mpv("playlist_prev", json!({}));
        }
    }

    pub fn playlist_next(&self) {
        if self.can_go_next() {
            self.send_mpv("playlist_next", json!({}));
        }
    }

    pub fn playlist_play(&self, index: usize) {
        self.send_mpv("playlist_play", json!({ "index": index as i64 }));
        self.close_modal();
    }

    pub fn playlist_remove(&self, index: usize) {
        self.playlist_row_menu.set(None);
        self.send_mpv("playlist_remove", json!({ "index": index as i64 }));
    }

    /// Moves playlist item at `from` to occupy destination slot `dest`, applying mpv's
    /// `playlist-move` indexing rule (`dest + 1` when moving downward).
    pub fn playlist_move_to_slot(&self, from: usize, dest: usize) {
        if from == dest {
            return;
        }
        let mpv_target = if from < dest { dest + 1 } else { dest };
        self.playlist_row_menu.set(None);
        self.send_mpv(
            "playlist_move",
            json!({ "from": from as i64, "to": mpv_target as i64 }),
        );
    }

    pub fn playlist_move(&self, from: usize, to: usize) {
        self.send_mpv(
            "playlist_move",
            json!({ "from": from as i64, "to": to as i64 }),
        );
    }

    pub fn toggle_shuffle(&self) {
        let next = !self.shuffle.get_untracked();
        self.shuffle.set(next);
        self.send_mpv("playlist_shuffle", json!({ "enabled": next }));
        self.show_toast(self.t_now(if next { "Shuffle On" } else { "Shuffle Off" }));
    }

    pub fn cycle_loop(&self) {
        let next = self.loop_mode.get_untracked().next();
        self.loop_mode.set(next);
        let mode_str = match next {
            LoopMode::Off => "off",
            LoopMode::Playlist => "playlist",
            LoopMode::File => "file",
        };
        self.send_mpv("set_loop", json!({ "mode": mode_str }));
        self.update_settings(|s| s.loop_state = next);
        self.show_toast(format!(
            "{}: {}",
            self.t_now("Loop"),
            self.t_now(next.label())
        ));
    }

    pub fn toggle_ab_loop(&self) {
        let both_on = self.ab_loop_a.get_untracked() && self.ab_loop_b.get_untracked();
        self.send_mpv("ab_loop", json!({ "clear": both_on }));
    }

    pub fn toggle_fullscreen(&self) {
        let next = !self.fullscreen.get_untracked();
        self.fullscreen.set(next);
        self.osd_hovered.set(false);
        self.last_mouse_pos.set(None);
        self.win_ref.with(|w| {
            w.set_mode(if next {
                WindowMode::FullScreen
            } else {
                WindowMode::Normal
            });
        });
        if !self.idle.get_untracked() {
            self.bump_osd();
        }
    }

    pub fn exit_fullscreen(&self) {
        if self.fullscreen.get_untracked() {
            self.fullscreen.set(false);
            self.osd_hovered.set(false);
            self.last_mouse_pos.set(None);
            self.win_ref.with(|w| w.set_mode(WindowMode::Normal));
            if !self.idle.get_untracked() {
                self.bump_osd();
            }
        }
    }

    pub fn toggle_elapsed_remaining(&self) {
        let next = !self.show_remaining.get_untracked();
        self.show_remaining.set(next);
        self.update_settings(|s| s.show_remaining = next);
    }

    pub fn load_single(&self, path: &str, append: bool) {
        let clean = strip_file_uri(path.trim());
        if clean.is_empty() {
            return;
        }
        if is_subtitle_file(&clean) && !self.idle.get_untracked() {
            self.send_mpv("add_sub", json!({ "path": clean }));
            self.show_toast(self.t_now("Subtitle Track Added"));
            return;
        }
        let mode = if append { "append-play" } else { "replace" };
        self.send_mpv("loadfile", json!({ "path": clean, "mode": mode }));
        self.bump_osd();
    }

    pub fn load_paths(&self, raw_paths: Vec<String>, append: bool) {
        let mut media = Vec::new();
        let mut subs = Vec::new();

        for raw in raw_paths {
            let clean = strip_file_uri(raw.trim());
            if clean.is_empty() {
                continue;
            }
            if is_subtitle_file(&clean) {
                subs.push(clean);
            } else {
                media.push(clean);
            }
        }

        if !media.is_empty() {
            self.send_mpv(
                "load_files",
                json!({ "paths": media, "append": append }),
            );
            self.bump_osd();
        }
        for sub in subs {
            self.send_mpv("add_sub", json!({ "path": sub }));
            self.show_toast(self.t_now("Subtitle Track Added"));
        }
    }

    // --- File Dialogs (native GTK FileDialog via nsh-core) --------------------------------

    pub fn prompt_open_files(&self, append: bool) {
        self.close_popups();
        let state = *self;
        let title = self.t_now(if append { "Add Files" } else { "Open Files" });
        let filter_name = self.t_now("Media Files");
        spawn(async move {
            let mut all_exts: Vec<&str> = Vec::new();
            all_exts.extend_from_slice(VIDEO_EXTS);
            all_exts.extend_from_slice(AUDIO_EXTS);
            all_exts.extend_from_slice(PLAYLIST_EXTS);

            let dlg = OpenDialog::files()
                .multiple(true)
                .title(title)
                .filter(FileFilter::new(filter_name, all_exts));

            if let Ok(Some(paths)) = pick_paths(dlg).await
                && !paths.is_empty()
            {
                let strings = paths
                    .into_iter()
                    .map(|p| p.to_string_lossy().into_owned())
                    .collect();
                state.load_paths(strings, append);
            }
        });
    }

    pub fn prompt_open_folder(&self, append: bool) {
        self.close_popups();
        let state = *self;
        let title = self.t_now(if append { "Add Folder" } else { "Open Folder" });
        spawn(async move {
            let dlg = OpenDialog::folders().title(title);
            if let Ok(Some(paths)) = pick_paths(dlg).await
                && !paths.is_empty()
            {
                let strings = paths
                    .into_iter()
                    .map(|p| p.to_string_lossy().into_owned())
                    .collect();
                state.load_paths(strings, append);
            }
        });
    }

    pub fn prompt_add_subtitle(&self) {
        self.close_popups();
        let state = *self;
        let title = self.t_now("Add Subtitle Track");
        let filter_name = self.t_now("Subtitles");
        spawn(async move {
            let dlg = OpenDialog::files()
                .multiple(true)
                .title(title)
                .filter(FileFilter::new(filter_name, SUB_EXTS.iter().copied()));
            if let Ok(Some(paths)) = pick_paths(dlg).await {
                for p in paths {
                    state.send_mpv("add_sub", json!({ "path": p.to_string_lossy() }));
                }
            }
        });
    }

    pub fn prompt_add_audio(&self) {
        self.close_popups();
        let state = *self;
        let title = self.t_now("Add Audio Track");
        let filter_name = self.t_now("Audio Files");
        spawn(async move {
            let dlg = OpenDialog::files()
                .multiple(true)
                .title(title)
                .filter(FileFilter::new(filter_name, AUDIO_EXTS.iter().copied()));
            if let Ok(Some(paths)) = pick_paths(dlg).await {
                for p in paths {
                    state.send_mpv("add_audio", json!({ "path": p.to_string_lossy() }));
                }
            }
        });
    }

    pub fn prompt_save_playlist(&self) {
        let state = *self;
        let title = self.t_now("Save Playlist");
        let default_name = format!("{}.m3u8", self.t_now("Playlist"));
        let filter_name = self.t_now("M3U8 Playlist");
        spawn(async move {
            let dlg = SaveDialog::new()
                .title(title)
                .file_name(default_name)
                .filter(FileFilter::new(filter_name, ["m3u8"]));
            if let Ok(Some(dest)) = pick_save_path(dlg).await {
                state.send_mpv("save_playlist", json!({ "dest": dest.to_string_lossy() }));
            }
        });
    }

    pub fn open_config_folder(&self) {
        let dir = self.paths.with(|p| p.config_dir.clone());
        spawn(async move {
            let _ = open_path(dir).await;
        });
    }

    pub fn reveal_file(&self, file_path: String) {
        let p = std::path::PathBuf::from(file_path);
        spawn(async move {
            let _ = reveal_path(p).await;
        });
    }

    // --- Video Options --------------------------------------------------------------------

    pub fn set_aspect_idx(&self, idx: usize) {
        let clamped = idx.min(ASPECT_LABELS.len() - 1);
        self.options.update(|o| o.aspect_idx = clamped);
        let val = if clamped == 0 {
            "no"
        } else {
            ASPECT_LABELS[clamped]
        };
        self.send_mpv(
            "set_prop",
            json!({ "name": "video-aspect-override", "value": val }),
        );
    }

    pub fn set_crop_idx(&self, idx: usize) {
        let clamped = idx.min(ASPECT_RATIOS.len() - 1);
        self.options.update(|o| {
            o.crop_idx = clamped;
            o.custom_crop = false;
        });
        match ASPECT_RATIOS[clamped] {
            None => self.send_mpv("set_crop", json!({ "ratio": null })),
            Some(target_ratio) => {
                self.send_mpv("set_crop", json!({ "ratio": target_ratio }));
            }
        }
    }

    pub fn rotate_by(&self, delta: i64) {
        let cur = self.options.get_untracked().rotate;
        let next = (cur + delta).rem_euclid(360);
        self.options.update(|o| o.rotate = next);
        self.send_mpv("set_prop", json!({ "name": "video-rotate", "value": next }));
    }

    pub fn reset_rotate(&self) {
        self.options.update(|o| o.rotate = 0);
        self.send_mpv("set_prop", json!({ "name": "video-rotate", "value": 0 }));
    }

    pub fn toggle_flip_h(&self) {
        self.options.update(|o| o.flip_h = !o.flip_h);
        self.send_mpv("toggle_flip_h", json!({}));
    }

    pub fn toggle_flip_v(&self) {
        self.options.update(|o| o.flip_v = !o.flip_v);
        self.send_mpv("toggle_flip_v", json!({}));
    }

    pub fn reset_flip(&self) {
        self.options.update(|o| {
            o.flip_h = false;
            o.flip_v = false;
        });
        self.send_mpv("reset_flip", json!({}));
    }

    pub fn set_zoom(&self, val: f64) {
        let v = (val.clamp(-3.0, 3.0) * 100.0).round() / 100.0;
        self.options.update(|o| o.zoom = v);
        self.send_mpv("set_prop", json!({ "name": "video-zoom", "value": v }));
    }

    pub fn set_eq(&self, name: &str, val: i64) {
        let v = val.clamp(-100, 100);
        self.options.update(|o| match name {
            "contrast" => o.contrast = v,
            "brightness" => o.brightness = v,
            "gamma" => o.gamma = v,
            "saturation" => o.saturation = v,
            "hue" => o.hue = v,
            _ => {}
        });
        self.send_mpv("set_prop", json!({ "name": name, "value": v }));
    }

    pub fn set_sub_delay(&self, val: f64) {
        let v = (val.clamp(-999.9, 999.9) * 10.0).round() / 10.0;
        self.options.update(|o| o.sub_delay = v);
        self.send_mpv("set_prop", json!({ "name": "sub-delay", "value": v }));
    }

    pub fn set_audio_delay(&self, val: f64) {
        let v = (val.clamp(-999.9, 999.9) * 10.0).round() / 10.0;
        self.options.update(|o| o.audio_delay = v);
        self.send_mpv("set_prop", json!({ "name": "audio-delay", "value": v }));
    }

    pub fn set_speed(&self, val: f64) {
        let v = (val.clamp(0.25, 10.0) * 100.0).round() / 100.0;
        self.speed.set(v);
        self.send_mpv("set_prop", json!({ "name": "speed", "value": v }));
    }

    pub fn reset_all_options(&self) {
        self.options.set(VideoOptions::default());
        self.speed.set(1.0);
        self.send_mpv("reset_all_options", json!({}));
        self.show_toast(self.t_now("Video Options Reset"));
    }

    // --- Settings & History ---------------------------------------------------------------

    pub fn update_settings(&self, f: impl FnOnce(&mut CineSettings)) {
        self.settings.update(f);
        let updated = self.settings.get_untracked();
        self.paths.with(|p| updated.save(p));
        if let Ok(val) = serde_json::to_value(&updated) {
            self.send_mpv("apply_settings", val);
        }
    }

    pub fn reload_history(&self) {
        let hist_path = self.paths.with(|p| p.watch_history_jsonl.clone());
        let lang = self.lang.get_untracked();
        let state = *self;
        spawn(async move {
            if let Ok(groups) = blocking(move || load_watch_history(&hist_path, lang)).await {
                state.history_groups.set(groups);
            }
        });
    }

    /// Resizes the active desktop window to match the current video dimensions and rotation
    /// across Linux, Windows, and macOS using NSH's cross-platform display & window bounds API.
    pub fn auto_resize_window(&self) {
        if !self.settings.get_untracked().auto_window_resize {
            return;
        }
        let mut vid_w = self.video_dwidth.get_untracked() as f64;
        let mut vid_h = self.video_dheight.get_untracked() as f64;
        if vid_w <= 0.0 || vid_h <= 0.0 {
            vid_w = self.video_w.get_untracked() as f64;
            vid_h = self.video_h.get_untracked() as f64;
        }
        if vid_w <= 0.0 || vid_h <= 0.0 {
            return;
        }
        let rotate = self.video_rotate.get_untracked();
        if rotate.rem_euclid(360) == 90 || rotate.rem_euclid(360) == 270 {
            std::mem::swap(&mut vid_w, &mut vid_h);
        }
        if self.fullscreen.get_untracked() {
            return;
        }
        let ws = self.win_ref.with(|w| w.state());
        if let Some(ws) = ws
            && matches!(ws.mode, WindowMode::FullScreen | WindowMode::Maximized)
        {
            return;
        }
        let active_display = ws
            .and_then(|w| w.display.and_then(display))
            .or_else(|| {
                let all = displays();
                all.iter()
                    .find(|d| d.primary)
                    .cloned()
                    .or_else(|| all.into_iter().next())
            });
        let (mon_w, mon_h, scale) = active_display
            .map(|d| {
                (
                    f64::from(d.visible_bounds.size.width.0),
                    f64::from(d.visible_bounds.size.height.0),
                    f64::from(d.scale_factor.max(1.0)),
                )
            })
            .unwrap_or((0.0, 0.0, 1.0));
        let (new_w, new_h) = crate::config::compute_window_size(vid_w, vid_h, mon_w, mon_h, scale);
        let cur_w = ws
            .map(|w| w.content_bounds.size.width.0.round() as i32)
            .unwrap_or(0);
        let cur_h = ws
            .map(|w| w.content_bounds.size.height.0.round() as i32)
            .unwrap_or(0);
        if (cur_w - new_w).abs() > 2 || (cur_h - new_h).abs() > 2 {
            self.win_ref.with(|w| {
                w.set_bounds(WindowFrame {
                    width: Some(px(new_w as f32)),
                    height: Some(px(new_h as f32)),
                    ..Default::default()
                });
            });
        }
    }

    pub fn remove_history_item(&self, target_path: &str, target_time: i64) {
        let hist_path = self.paths.with(|p| p.watch_history_jsonl.clone());
        if remove_watch_history_entry(&hist_path, target_path, target_time) {
            self.reload_history();
        }
    }

    pub fn clear_all_history(&self) {
        let hist_path = self.paths.with(|p| p.watch_history_jsonl.clone());
        if clear_watch_history(&hist_path) {
            self.history_groups.set(Vec::new());
            self.show_toast(self.t_now("Watch History Cleared"));
        }
    }

    pub fn save_session(&self, clear: bool) {
        self.close_popups();
        self.update_settings(|s| s.save_session = !clear);
        self.send_mpv("save_session", json!({ "clear": clear, "close": false }));
    }

    pub fn save_session_and_close(&self) {
        self.close_popups();
        self.update_settings(|s| s.save_session = true);
        self.send_mpv("save_session", json!({ "clear": false, "close": true }));
    }
}

impl Default for CineState {
    fn default() -> Self {
        Self::new()
    }
}

/// Bridges `nsh-longbridge`'s built-in UI labels (Close, Loading, Back, etc.) into Cine NSH's
/// 26-language GNU Gettext catalog.
fn install_longbridge_translator(lang: &'static str) {
    use nsh_longbridge::foundation::labels::Label;
    nsh_longbridge::set_translator(move |label: Label| {
        let msgid = match label {
            Label::Loading => "Loading",
            Label::Close => "Close",
            Label::Back => "Back",
            _ => return None,
        };
        let translated = i18n::translate(lang, msgid);
        Some(SharedString::from(translated))
    });
}
