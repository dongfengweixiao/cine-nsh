//! Reactive NSH application state (`CineState`) and mpv command/event bridge.

use std::time::Duration;

use nsh_core::{
    JsonValue,
    desktop::WindowMode,
    element::desktop::{WindowRef, current_window},
    file_dialog::{FileFilter, OpenDialog, SaveDialog},
    prelude::*,
};
use serde_json::json;

use crate::{
    config::{
        ASPECT_LABELS, ASPECT_RATIOS, AUDIO_EXTS, CinePaths, CineSettings, HistoryDayGroup,
        LoopMode, PLAYLIST_EXTS, SUB_EXTS, VIDEO_EXTS, clear_watch_history, display_title_for_path,
        is_audio_file, is_subtitle_file, load_watch_history, remove_watch_history_entry,
        resolve_lang_name, strip_file_uri,
    },
    i18n,
};

#[derive(Debug, Clone, PartialEq)]
pub struct TrackInfo {
    pub id: i64,
    pub track_type: String,
    pub title: Option<String>,
    pub lang: Option<String>,
    pub codec: Option<String>,
    pub selected: bool,
    pub external: bool,
    pub default_track: bool,
    pub albumart: bool,
}

impl TrackInfo {
    pub fn display_label(&self, lang: &str) -> String {
        let mut parts = Vec::new();
        if let Some(t) = self.title.as_deref().filter(|s| !s.trim().is_empty()) {
            parts.push(t.to_owned());
        }
        if let Some(code) = self.lang.as_deref().filter(|s| !s.trim().is_empty()) {
            let resolved = resolve_lang_name(Some(code))
                .map(ToOwned::to_owned)
                .unwrap_or_else(|| code.to_uppercase());
            if !parts
                .iter()
                .any(|p| p.eq_ignore_ascii_case(&resolved))
            {
                parts.push(resolved);
            }
        }
        if parts.is_empty() {
            parts.push(format!("{} {}", i18n::translate(lang, "Track"), self.id));
        }
        if let Some(codec) = self.codec.as_deref().filter(|s| !s.trim().is_empty()) {
            parts.push(format!("[{}]", codec.to_uppercase()));
        }
        parts.join(" · ")
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct ChapterInfo {
    pub index: i64,
    pub title: String,
    pub time: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct PlaylistItem {
    pub index: usize,
    pub filename: String,
    pub title: String,
    pub playing: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActivePopover {
    None,
    OpenMenu,
    MainMenu,
    Volume,
    Subtitles,
    AudioTracks,
    VideoTracks,
    Chapters,
    Options,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActiveModal {
    None,
    OpenUrl { append: bool },
    Playlist,
    History,
    Preferences,
    Shortcuts,
    About,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ContextMenuPos {
    pub x: f32,
    pub y: f32,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct VideoOptions {
    pub aspect_idx: usize,
    pub crop_idx: usize,
    pub custom_crop: bool,
    pub rotate: i64,
    pub flip_h: bool,
    pub flip_v: bool,
    pub zoom: f64,
    pub contrast: i64,
    pub brightness: i64,
    pub gamma: i64,
    pub saturation: i64,
    pub hue: i64,
    pub sub_delay: f64,
    pub audio_delay: f64,
}

impl Default for VideoOptions {
    fn default() -> Self {
        Self {
            aspect_idx: 0,
            crop_idx: 0,
            custom_crop: false,
            rotate: 0,
            flip_h: false,
            flip_v: false,
            zoom: 0.0,
            contrast: 0,
            brightness: 0,
            gamma: 0,
            saturation: 0,
            hue: 0,
            sub_delay: 0.0,
            audio_delay: 0.0,
        }
    }
}

impl VideoOptions {
    pub fn has_any_modified(&self, speed: f64) -> bool {
        self.aspect_idx != 0
            || self.crop_idx != 0
            || self.custom_crop
            || self.rotate != 0
            || self.flip_h
            || self.flip_v
            || self.zoom.abs() > 0.001
            || self.contrast != 0
            || self.brightness != 0
            || self.gamma != 0
            || self.saturation != 0
            || self.hue != 0
            || self.sub_delay.abs() > 0.001
            || self.audio_delay.abs() > 0.001
            || (speed - 1.0).abs() > 0.001
    }
}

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

    // Tracks & chapters
    pub tracks: Signal<Vec<TrackInfo>>,
    pub selected_vid: Signal<String>,
    pub selected_aid: Signal<String>,
    pub selected_sid: Signal<String>,
    pub selected_secondary_sid: Signal<String>,
    pub sub_visible: Signal<bool>,
    pub chapters: Signal<Vec<ChapterInfo>>,
    pub current_chapter: Signal<i64>,

    // Playlist & loop
    pub playlist: Signal<Vec<PlaylistItem>>,
    pub playlist_pos: Signal<i64>,
    pub playlist_count: Signal<i64>,
    pub shuffle: Signal<bool>,
    pub loop_mode: Signal<LoopMode>,
    pub ab_loop_a: Signal<bool>,
    pub ab_loop_b: Signal<bool>,

    // Video options
    pub options: Signal<VideoOptions>,
    pub options_dropdown: Signal<Option<&'static str>>,

    // UI chrome
    pub osd_visible: Signal<bool>,
    pub osd_hide_seq: Signal<u64>,
    pub fullscreen: Signal<bool>,
    pub active_popover: Signal<ActivePopover>,
    pub active_modal: Signal<ActiveModal>,
    pub context_menu: Signal<Option<ContextMenuPos>>,
    pub drag_hover: Signal<bool>,
    pub toast_text: Signal<Option<String>>,
    pub toast_seq: Signal<u64>,
    pub center_badge: Signal<Option<String>>,
    pub center_badge_seq: Signal<u64>,

    // Settings & History
    pub settings: Signal<CineSettings>,
    pub history_groups: Signal<Vec<HistoryDayGroup>>,
    pub history_show_all: Signal<bool>,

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
        let paths = CinePaths::resolve();
        let initial_settings = CineSettings::load(&paths);
        let initial_vol = initial_settings.volume as f64;
        let initial_loop = initial_settings.loop_state;
        let initial_remaining = initial_settings.show_remaining;
        let win = current_window();
        let initial_lang = i18n::resolve_lang_from_nsh(locale_settings(), locale());
        let lang = signal(initial_lang);
        effect(move || {
            let resolved = i18n::resolve_lang_from_nsh(locale_settings(), locale());
            if lang.get_untracked() != resolved {
                lang.set(resolved);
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

            title: signal("Cine".to_owned()),
            filename: signal(String::new()),
            path: signal(String::new()),
            video_w: signal(0),
            video_h: signal(0),

            tracks: signal(Vec::new()),
            selected_vid: signal("auto".to_owned()),
            selected_aid: signal("auto".to_owned()),
            selected_sid: signal("auto".to_owned()),
            selected_secondary_sid: signal("no".to_owned()),
            sub_visible: signal(true),
            chapters: signal(Vec::new()),
            current_chapter: signal(-1),

            playlist: signal(Vec::new()),
            playlist_pos: signal(-1),
            playlist_count: signal(0),
            shuffle: signal(false),
            loop_mode: signal(initial_loop),
            ab_loop_a: signal(false),
            ab_loop_b: signal(false),

            options: signal(VideoOptions::default()),
            options_dropdown: signal(None),

            osd_visible: signal(true),
            osd_hide_seq: signal(0),
            fullscreen: signal(false),
            active_popover: signal(ActivePopover::None),
            active_modal: signal(ActiveModal::None),
            context_menu: signal(None),
            drag_hover: signal(false),
            toast_text: signal(None),
            toast_seq: signal(0),
            center_badge: signal(None),
            center_badge_seq: signal(0),

            settings: signal(initial_settings),
            history_groups: signal(Vec::new()),
            history_show_all: signal(false),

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
        let next = self.toast_seq.get_untracked().wrapping_add(1);
        self.toast_seq.set(next);
        self.toast_text.set(Some(msg.into()));
        let state = *self;
        let _ = set_timeout(Duration::from_millis(2400), move || {
            if state.toast_seq.get_untracked() == next {
                state.toast_text.set(None);
            }
        });
    }

    pub fn flash_center_badge(&self, icon: impl Into<String>) {
        let next = self.center_badge_seq.get_untracked().wrapping_add(1);
        self.center_badge_seq.set(next);
        self.center_badge.set(Some(icon.into()));
        let state = *self;
        let _ = set_timeout(Duration::from_millis(650), move || {
            if state.center_badge_seq.get_untracked() == next {
                state.center_badge.set(None);
            }
        });
    }

    pub fn bump_osd(&self) {
        self.osd_visible.set(true);
        let next = self.osd_hide_seq.get_untracked().wrapping_add(1);
        self.osd_hide_seq.set(next);
        let state = *self;
        let _ = set_timeout(Duration::from_millis(2600), move || {
            if state.osd_hide_seq.get_untracked() != next {
                return;
            }
            if !state.idle.get_untracked()
                && !state.paused.get_untracked()
                && state.active_popover.get_untracked() == ActivePopover::None
                && state.active_modal.get_untracked() == ActiveModal::None
                && state.context_menu.get_untracked().is_none()
                && !state.seeking_drag.get_untracked()
            {
                state.osd_visible.set(false);
            }
        });
    }

    pub fn close_popups(&self) {
        self.active_popover.set(ActivePopover::None);
        self.options_dropdown.set(None);
        self.context_menu.set(None);
    }

    pub fn toggle_popover(&self, pop: ActivePopover) {
        self.context_menu.set(None);
        let cur = self.active_popover.get_untracked();
        if cur == pop {
            self.active_popover.set(ActivePopover::None);
            self.options_dropdown.set(None);
        } else {
            if pop == ActivePopover::Options {
                self.options_dropdown.set(None);
                self.send_mpv("refresh_options", json!({}));
            }
            self.active_popover.set(pop);
            self.osd_visible.set(true);
        }
    }

    pub fn open_modal(&self, modal: ActiveModal) {
        self.close_popups();
        if modal == ActiveModal::History {
            self.reload_history();
        }
        if modal == ActiveModal::Playlist {
            self.playlist_search.set(String::new());
            self.playlist_search_open.set(false);
            self.playlist_add_menu_open.set(false);
            self.playlist_row_menu.set(None);
            self.playlist_drag_from.set(None);
            self.playlist_drag_over.set(None);
            self.send_mpv("refresh_playlist", json!({}));
        }
        self.active_modal.set(modal);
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
        self.playlist_add_menu_open.set(false);
        self.playlist_row_menu.set(None);
        self.playlist_drag_from.set(None);
        self.playlist_drag_over.set(None);
        self.active_modal.set(ActiveModal::None);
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
        self.send_mpv("set_volume", json!({ "volume": clamped }));
        self.update_settings(|s| s.volume = clamped.round() as i32);
    }

    pub fn add_volume(&self, delta: f64) {
        let next = (self.volume.get_untracked() + delta).clamp(0.0, 150.0);
        self.set_volume(next);
        self.show_toast(format!("{}: {}%", self.t_now("Volume"), next.round() as i32));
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
        self.send_mpv("ab_loop", json!({}));
    }

    pub fn toggle_fullscreen(&self) {
        let next = !self.fullscreen.get_untracked();
        self.fullscreen.set(next);
        self.win_ref.with(|w| {
            w.set_mode(if next {
                WindowMode::FullScreen
            } else {
                WindowMode::Normal
            });
        });
        self.bump_osd();
    }

    pub fn exit_fullscreen(&self) {
        if self.fullscreen.get_untracked() {
            self.fullscreen.set(false);
            self.win_ref.with(|w| w.set_mode(WindowMode::Normal));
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
        let groups = load_watch_history(&hist_path, lang);
        self.history_groups.set(groups);
        self.history_show_all.set(false);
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
        self.send_mpv("save_session", json!({ "clear": clear }));
    }

    // --- Event Ingestion from MpvVideoComponent (or Headless Tests) -----------------------

    pub fn handle_mpv_event(&self, event: &NativeEvent) {
        match event.name.as_ref() {
            "loading" => {
                let loading = event
                    .data
                    .get("loading")
                    .and_then(|v| v.as_bool())
                    .unwrap_or(false);
                self.loading.set(loading);
            }
            "toast" => {
                if let Some(msg) = event.data.get("message").and_then(|v| v.as_str()) {
                    self.show_toast(msg);
                }
            }
            "error" => {
                self.loading.set(false);
                if let Some(msg) = event.data.get("message").and_then(|v| v.as_str()) {
                    self.show_toast(msg);
                }
            }
            "flip_state" => {
                let h = event.data.get("h").and_then(|v| v.as_bool()).unwrap_or(false);
                let v = event.data.get("v").and_then(|v| v.as_bool()).unwrap_or(false);
                self.options.update(|o| {
                    o.flip_h = h;
                    o.flip_v = v;
                });
            }
            "prop" => {
                let Some(name) = event.data.get("name").and_then(|v| v.as_str()) else {
                    return;
                };
                let value = event.data.get("value").unwrap_or(&JsonValue::Null);
                self.apply_mpv_property(name, value);
            }
            _ => {}
        }
    }

    pub fn apply_mpv_property(&self, name: &str, value: &JsonValue) {
        match name {
            "idle-active" => {
                if let Some(idle) = value.as_bool() {
                    self.idle.set(idle);
                    if idle {
                        self.osd_visible.set(true);
                        self.loading.set(false);
                        self.buffering.set(false);
                        self.title.set("Cine".to_owned());
                        self.time_pos.set(0.0);
                        self.duration.set(0.0);
                        self.tracks.set(Vec::new());
                        self.chapters.set(Vec::new());
                    }
                }
            }
            "pause" => {
                if let Some(p) = value.as_bool() {
                    self.paused.set(p);
                    if p {
                        self.osd_visible.set(true);
                    }
                }
            }
            "eof-reached" => {
                if let Some(e) = value.as_bool() {
                    self.eof.set(e);
                }
            }
            "paused-for-cache" => {
                if let Some(b) = value.as_bool() {
                    self.buffering.set(b);
                }
            }
            "time-pos" => {
                if !self.seeking_drag.get_untracked()
                    && let Some(t) = value.as_f64()
                {
                    self.time_pos.set(t.max(0.0));
                }
            }
            "duration" => {
                if let Some(d) = value.as_f64() {
                    self.duration.set(d.max(0.0));
                }
            }
            "volume" => {
                if let Some(v) = value.as_f64() {
                    self.volume.set(v.clamp(0.0, 150.0));
                }
            }
            "mute" => {
                if let Some(m) = value.as_bool() {
                    self.muted.set(m);
                }
            }
            "speed" => {
                if let Some(s) = value.as_f64() {
                    self.speed.set(s);
                }
            }
            "media-title" => {
                if let Some(t) = value.as_str()
                    && !t.is_empty()
                {
                    self.title.set(t.to_owned());
                }
            }
            "filename" => {
                if let Some(f) = value.as_str() {
                    self.filename.set(f.to_owned());
                    if self.title.get_untracked() == "Cine" && !f.is_empty() {
                        self.title.set(display_title_for_path(f, None));
                    }
                }
            }
            "path" => {
                if let Some(p) = value.as_str() {
                    self.path.set(p.to_owned());
                    if is_audio_file(p) {
                        self.is_audio_only.set(true);
                    }
                }
            }
            "video-params/w" => {
                if let Some(w) = value.as_i64() {
                    self.video_w.set(w);
                }
            }
            "video-params/h" => {
                if let Some(h) = value.as_i64() {
                    self.video_h.set(h);
                }
            }
            "playlist-pos" => {
                if let Some(pos) = value.as_i64() {
                    self.playlist_pos.set(pos);
                    self.playlist.update(|items| {
                        for item in items.iter_mut() {
                            item.playing = (item.index as i64) == pos;
                        }
                    });
                }
            }
            "playlist-count" => {
                if let Some(cnt) = value.as_i64() {
                    self.playlist_count.set(cnt);
                }
            }
            "playlist" => {
                if let Some(arr) = value.as_array() {
                    let items: Vec<PlaylistItem> = arr
                        .iter()
                        .enumerate()
                        .filter_map(|(i, item)| {
                            let filename = item.get("filename")?.as_str()?.to_owned();
                            let raw_title = item.get("title").and_then(|v| v.as_str());
                            let title = display_title_for_path(&filename, raw_title);
                            let playing = item
                                .get("current")
                                .or_else(|| item.get("playing"))
                                .and_then(|v| v.as_bool())
                                .unwrap_or(false);
                            Some(PlaylistItem {
                                index: i,
                                filename,
                                title,
                                playing,
                            })
                        })
                        .collect();
                    self.playlist_count.set(items.len() as i64);
                    self.playlist.set(items);
                }
            }
            "track-list" => {
                if let Some(arr) = value.as_array() {
                    let parsed: Vec<TrackInfo> = arr
                        .iter()
                        .filter_map(|item| {
                            let id = item.get("id")?.as_i64()?;
                            let track_type = item.get("type")?.as_str()?.to_owned();
                            Some(TrackInfo {
                                id,
                                track_type,
                                title: item
                                    .get("title")
                                    .and_then(|v| v.as_str())
                                    .map(ToOwned::to_owned),
                                lang: item
                                    .get("lang")
                                    .and_then(|v| v.as_str())
                                    .map(ToOwned::to_owned),
                                codec: item
                                    .get("codec")
                                    .and_then(|v| v.as_str())
                                    .map(ToOwned::to_owned),
                                selected: item
                                    .get("selected")
                                    .and_then(|v| v.as_bool())
                                    .unwrap_or(false),
                                external: item
                                    .get("external")
                                    .and_then(|v| v.as_bool())
                                    .unwrap_or(false),
                                default_track: item
                                    .get("default")
                                    .and_then(|v| v.as_bool())
                                    .unwrap_or(false),
                                albumart: item
                                    .get("albumart")
                                    .and_then(|v| v.as_bool())
                                    .unwrap_or(false),
                            })
                        })
                        .collect();
                    let has_non_albumart_video = parsed
                        .iter()
                        .any(|t| t.track_type == "video" && !t.albumart);
                    let has_audio = parsed.iter().any(|t| t.track_type == "audio");
                    self.is_audio_only
                        .set(has_audio && !has_non_albumart_video);
                    self.tracks.set(parsed);
                }
            }
            "chapter-list" => {
                if let Some(arr) = value.as_array() {
                    let chapter_word = self.t_now("Chapter");
                    let parsed: Vec<ChapterInfo> = arr
                        .iter()
                        .enumerate()
                        .map(|(i, item)| ChapterInfo {
                            index: i as i64,
                            title: item
                                .get("title")
                                .and_then(|v| v.as_str())
                                .filter(|s| !s.is_empty())
                                .map(ToOwned::to_owned)
                                .unwrap_or_else(|| format!("{chapter_word} {}", i + 1)),
                            time: item.get("time").and_then(|v| v.as_f64()).unwrap_or(0.0),
                        })
                        .collect();
                    self.chapters.set(parsed);
                }
            }
            "chapter" => {
                if let Some(ch) = value.as_i64() {
                    self.current_chapter.set(ch);
                }
            }
            "vid" => {
                self.selected_vid.set(json_id_str(value));
            }
            "aid" => {
                self.selected_aid.set(json_id_str(value));
            }
            "sid" => {
                self.selected_sid.set(json_id_str(value));
            }
            "secondary-sid" => {
                self.selected_secondary_sid.set(json_id_str(value));
            }
            "sub-visibility" => {
                if let Some(v) = value.as_bool() {
                    self.sub_visible.set(v);
                }
            }
            "ab-loop-a" => {
                let set = value.as_str().is_some_and(|s| s != "no" && !s.is_empty());
                self.ab_loop_a.set(set);
            }
            "ab-loop-b" => {
                let set = value.as_str().is_some_and(|s| s != "no" && !s.is_empty());
                self.ab_loop_b.set(set);
            }
            "loop-file" => {
                if value.as_str() == Some("inf") {
                    self.loop_mode.set(LoopMode::File);
                }
            }
            "loop-playlist" => {
                if value.as_str() == Some("inf") {
                    self.loop_mode.set(LoopMode::Playlist);
                }
            }
            "video-aspect-override" => {
                if let Some(val) = value.as_f64() {
                    let idx = match_aspect_override(val);
                    self.options.update(|o| o.aspect_idx = idx);
                }
            }
            "video-crop" => {
                if let Some(crop_str) = value.as_str() {
                    let (idx, custom) = match_crop_string(crop_str);
                    self.options.update(|o| {
                        o.crop_idx = idx;
                        o.custom_crop = custom;
                    });
                }
            }
            "video-rotate" => {
                if let Some(r) = value.as_i64() {
                    self.options.update(|o| o.rotate = r.rem_euclid(360));
                }
            }
            "video-zoom" => {
                if let Some(z) = value.as_f64() {
                    self.options.update(|o| o.zoom = z);
                }
            }
            "contrast" => {
                if let Some(v) = value.as_i64() {
                    self.options.update(|o| o.contrast = v);
                }
            }
            "brightness" => {
                if let Some(v) = value.as_i64() {
                    self.options.update(|o| o.brightness = v);
                }
            }
            "gamma" => {
                if let Some(v) = value.as_i64() {
                    self.options.update(|o| o.gamma = v);
                }
            }
            "saturation" => {
                if let Some(v) = value.as_i64() {
                    self.options.update(|o| o.saturation = v);
                }
            }
            "hue" => {
                if let Some(v) = value.as_i64() {
                    self.options.update(|o| o.hue = v);
                }
            }
            "sub-delay" => {
                if let Some(v) = value.as_f64() {
                    self.options.update(|o| o.sub_delay = v);
                }
            }
            "audio-delay" => {
                if let Some(v) = value.as_f64() {
                    self.options.update(|o| o.audio_delay = v);
                }
            }
            _ => {}
        }
    }
}

fn json_id_str(v: &JsonValue) -> String {
    match v {
        JsonValue::String(s) => s.clone(),
        JsonValue::Number(n) => n.to_string(),
        JsonValue::Bool(false) | JsonValue::Null => "no".to_owned(),
        JsonValue::Bool(true) => "auto".to_owned(),
        _ => "no".to_owned(),
    }
}

/// Maps mpv's `video-aspect-override` numeric value back into `ASPECT_RATIOS` index
/// (matching original `options.py:_on_active_changed`).
pub fn match_aspect_override(val: f64) -> usize {
    if !val.is_finite() || val <= 0.0 {
        return 0;
    }
    for (i, r) in ASPECT_RATIOS.iter().enumerate().skip(1) {
        if let Some(ratio) = r
            && (val - *ratio).abs() < 0.001
        {
            return i;
        }
    }
    0
}

/// Maps mpv's `video-crop` string (e.g. `"1900x958"` or `"1900x958+0+60"`) back into
/// `(preset_idx, is_custom_nonempty_crop)` (matching `options.py:_on_active_changed`).
pub fn match_crop_string(crop_str: &str) -> (usize, bool) {
    let trimmed = crop_str.trim();
    if trimmed.is_empty() {
        return (0, false);
    }
    let Some((w_part, rest)) = trimmed.split_once('x') else {
        return (0, true);
    };
    let h_part = rest.split(['+', '-']).next().unwrap_or(rest);
    let (Ok(w), Ok(h)) = (w_part.parse::<f64>(), h_part.parse::<f64>()) else {
        return (0, true);
    };
    if w <= 0.0 || h <= 0.0 {
        return (0, true);
    }
    let current_ratio = w / h;
    for (i, r) in ASPECT_RATIOS.iter().enumerate().skip(1) {
        if let Some(ratio) = r
            && (current_ratio - *ratio).abs() < 0.01
        {
            return (i, false);
        }
    }
    (0, true)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn aspect_and_crop_matching_aligns_with_cine_options() {
        assert_eq!(match_aspect_override(-1.0), 0);
        assert_eq!(match_aspect_override(16.0 / 9.0), 1);
        assert_eq!(match_aspect_override(4.0 / 3.0), 2);
        assert_eq!(match_aspect_override(2.35), 7);

        assert_eq!(match_crop_string(""), (0, false));
        assert_eq!(match_crop_string("1920x1080"), (1, false));
        assert_eq!(match_crop_string("1920x817+0+131"), (7, false));
        assert_eq!(match_crop_string("1200x700"), (0, true));
    }
}
