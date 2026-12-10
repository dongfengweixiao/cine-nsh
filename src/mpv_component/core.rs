//! Platform-agnostic `libmpv` playback core shared across Linux, Windows, and macOS backends.

use std::{
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    thread::{self, JoinHandle},
    time::{Duration, Instant},
};

use nsh_core::JsonValue;
use serde_json::json;

use super::events::{
    MpvEmitter, create_configured_mpv, create_thumb_mpv, hwdec_mode, spawn_event_loop,
};
use crate::{
    config::{CinePaths, CineSettings, is_same_playlist, write_m3u8_playlist},
    i18n::tr_sys,
    mpv_ffi::{MpvClient, MpvEvent},
};

/// Result of routing a native component command through [`MpvCore::handle_command`].
pub(super) enum CommandOutcome {
    Handled,
    /// `apply_settings` was applied to libmpv; platform backend may also apply platform toggles.
    SettingsApplied(#[cfg_attr(not(target_os = "linux"), allow(dead_code))] CineSettings),
    /// The app requested quitting after watch-later handling.
    QuitRequested { force_watch_later: bool },
    /// Platform-specific command (e.g., chrome visibility, native dialogs, auto-resize).
    Unhandled,
}

/// Shared libmpv controller used by Linux (OpenGL), Windows (Direct2D), and macOS (AppKit) backends.
pub(super) struct MpvCore {
    pub(super) client: Arc<MpvClient>,
    pub(super) paths: CinePaths,
    pub(super) emit: MpvEmitter,
    #[cfg_attr(not(target_os = "linux"), allow(dead_code))]
    pub(super) auto_window_resize: bool,
    pub(super) save_video_position: bool,
    pub(super) initial_settings: CineSettings,
    stop_flag: Arc<AtomicBool>,
    event_thread: Option<JoinHandle<()>>,
}

impl MpvCore {
    pub(super) fn new(emit: MpvEmitter) -> Self {
        let paths = CinePaths::resolve();
        let settings = CineSettings::load(&paths);
        let client = Arc::new(
            create_configured_mpv(&paths, &settings).expect("Failed to initialize libmpv"),
        );

        let stop_flag = Arc::new(AtomicBool::new(false));
        let event_thread = spawn_event_loop(
            Arc::clone(&client),
            Arc::clone(&emit),
            Arc::clone(&stop_flag),
            paths.clone(),
        );

        Self {
            client,
            paths,
            emit,
            auto_window_resize: settings.auto_window_resize,
            save_video_position: settings.save_video_position,
            initial_settings: settings,
            stop_flag,
            event_thread: Some(event_thread),
        }
    }

    /// Loads CLI-supplied files or restores the saved session after the render surface is ready.
    #[cfg_attr(target_os = "linux", allow(dead_code))]
    pub(super) fn load_initial_or_session(&self, initial_files: &[String]) {
        if !initial_files.is_empty() {
            for (idx, file) in initial_files.iter().enumerate() {
                let mode = if idx == 0 { "replace" } else { "append-play" };
                let _ = self.client.command_async(&["loadfile", file, mode]);
            }
        } else if self.initial_settings.save_session
            && self.paths.last_playlist_file.exists()
            && std::fs::metadata(&self.paths.last_playlist_file).is_ok_and(|m| m.len() > 0)
        {
            let p = self
                .paths
                .last_playlist_file
                .to_string_lossy()
                .into_owned();
            let _ = self.client.command_async(&["loadfile", &p, "replace"]);
            (self.emit)("toast", json!({ "message": tr_sys("Session Restored") }));
        }
    }

    pub(super) fn apply_settings(&mut self, s: &CineSettings) {
        self.auto_window_resize = s.auto_window_resize;
        self.save_video_position = s.save_video_position;
        let _ = self
            .client
            .set_property_flag("save-position-on-quit", s.save_video_position);
        let _ = self.client.set_property_string("alang", &s.audio_languages);
        let _ = self
            .client
            .set_property_string("slang", &s.subtitle_languages);
        let _ = self
            .client
            .set_property_string("sub-color", &s.subtitle_color);
        let _ = self.client.set_property_double("sub-scale", s.subtitle_scale);
        let _ = self
            .client
            .set_property_string("sub-font", &s.subtitle_font);
        let _ = self
            .client
            .set_property_flag("auto-window-resize", s.auto_window_resize);

        if s.subtitle_bg {
            let _ = self
                .client
                .set_property_string("sub-border-style", "background-box");
            let _ = self.client.set_property_double("sub-shadow-offset", 8.0);
            let _ = self
                .client
                .set_property_string("sub-back-color", &s.subtitle_bg_color);
            let _ = self
                .client
                .set_property_string("sub-border-color", &s.subtitle_bg_color);
        } else {
            let _ = self
                .client
                .set_property_string("sub-border-style", "outline-and-shadow");
            let _ = self.client.set_property_double("sub-shadow-offset", 0.6);
            let _ = self
                .client
                .set_property_string("sub-border-color", "#B6000000");
            let _ = self
                .client
                .set_property_string("sub-shadow-color", "#97000000");
        }

        let _ = self
            .client
            .set_property_string("hwdec", hwdec_mode(s.hwdec));

        if s.normalize_volume {
            let _ = self
                .client
                .command_async(&["af", "add", "@cine_loudnorm:lavfi=[loudnorm=I=-20]"]);
        } else {
            let _ = self
                .client
                .command_async(&["af", "remove", "@cine_loudnorm"]);
        }
    }

    pub(super) fn emit_playlist_snapshot(&self) {
        if let Some(pl) = self.client.get_property_json("playlist") {
            (self.emit)("prop", json!({ "name": "playlist", "value": pl }));
        }
        if let Some(pos) = self.client.get_property_i64("playlist-pos") {
            (self.emit)("prop", json!({ "name": "playlist-pos", "value": pos }));
        }
        if let Some(cnt) = self.client.get_property_i64("playlist-count") {
            (self.emit)("prop", json!({ "name": "playlist-count", "value": cnt }));
        }
    }

    pub(super) fn emit_options_snapshot(&self) {
        if let Some(v) = self.client.get_property_double("video-aspect-override") {
            (self.emit)(
                "prop",
                json!({ "name": "video-aspect-override", "value": v }),
            );
        }
        let crop = self
            .client
            .get_property_string("video-crop")
            .unwrap_or_default();
        (self.emit)("prop", json!({ "name": "video-crop", "value": crop }));

        for int_prop in [
            "video-rotate",
            "contrast",
            "brightness",
            "gamma",
            "saturation",
            "hue",
        ] {
            if let Some(v) = self.client.get_property_i64(int_prop) {
                (self.emit)("prop", json!({ "name": int_prop, "value": v }));
            }
        }
        for dbl_prop in ["video-zoom", "sub-delay", "audio-delay", "speed"] {
            if let Some(v) = self.client.get_property_double(dbl_prop) {
                (self.emit)("prop", json!({ "name": dbl_prop, "value": v }));
            }
        }
        let flip_h_str = self.paths.flip_h_shader.to_string_lossy().into_owned();
        let flip_v_str = self.paths.flip_v_shader.to_string_lossy().into_owned();
        let shaders = self
            .client
            .get_property_json("glsl-shaders")
            .and_then(|v| v.as_array().cloned())
            .unwrap_or_default();
        let flip_h = shaders
            .iter()
            .any(|s| s.as_str() == Some(flip_h_str.as_str()));
        let flip_v = shaders
            .iter()
            .any(|s| s.as_str() == Some(flip_v_str.as_str()));
        (self.emit)("flip_state", json!({ "h": flip_h, "v": flip_v }));
    }

    pub(super) fn current_playlist_filenames(&self) -> Vec<String> {
        self.client
            .get_property_json("playlist")
            .and_then(|v| v.as_array().cloned())
            .unwrap_or_default()
            .into_iter()
            .filter_map(|item| item.get("filename")?.as_str().map(ToOwned::to_owned))
            .collect()
    }

    pub(super) fn write_watch_later_if_needed(&self, force: bool) {
        let same_pl = is_same_playlist(
            &self.paths.last_playlist_file,
            &self.current_playlist_filenames(),
        );
        if force || self.save_video_position || same_pl {
            let _ = self.client.command(&["write-watch-later-config"]);
        }
    }

    pub(super) fn save_session(&self, clear: bool) {
        let items: Vec<(String, Option<String>)> = if clear {
            Vec::new()
        } else {
            self.client
                .get_property_json("playlist")
                .and_then(|v| v.as_array().cloned())
                .unwrap_or_default()
                .into_iter()
                .filter_map(|item| {
                    let path = item.get("filename")?.as_str()?.to_owned();
                    let title = item
                        .get("title")
                        .and_then(|t| t.as_str())
                        .map(|t| t.to_owned());
                    Some((path, title))
                })
                .collect()
        };

        if let Err(e) = write_m3u8_playlist(&self.paths.last_playlist_file, &items) {
            log::error!("Failed to save session: {e}");
        }
    }

    pub(super) fn handle_command(&mut self, name: &str, args: &JsonValue) -> CommandOutcome {
        match name {
            "loadfile" => {
                if let Some(path) = args.get("path").and_then(|v| v.as_str()) {
                    let mode = args
                        .get("mode")
                        .and_then(|v| v.as_str())
                        .unwrap_or("replace");
                    let _ = self.client.command_async(&["loadfile", path, mode]);
                    if mode == "replace" {
                        let _ = self.client.set_property_flag("pause", false);
                    }
                }
                CommandOutcome::Handled
            }
            "load_files" => {
                if let Some(arr) = args.get("paths").and_then(|v| v.as_array()) {
                    let append = args.get("append").and_then(|v| v.as_bool()).unwrap_or(false);
                    for (i, item) in arr.iter().enumerate() {
                        if let Some(p) = item.as_str() {
                            let mode = if i == 0 && !append {
                                "replace"
                            } else {
                                "append-play"
                            };
                            let _ = self.client.command_async(&["loadfile", p, mode]);
                        }
                    }
                    if !append {
                        let _ = self.client.set_property_flag("pause", false);
                    }
                }
                CommandOutcome::Handled
            }
            "add_sub" => {
                if let Some(path) = args.get("path").and_then(|v| v.as_str()) {
                    let _ = self.client.command_async(&["sub-add", path, "select"]);
                }
                CommandOutcome::Handled
            }
            "add_audio" => {
                if let Some(path) = args.get("path").and_then(|v| v.as_str()) {
                    let _ = self.client.command_async(&["audio-add", path, "select"]);
                }
                CommandOutcome::Handled
            }
            "cycle_pause" => {
                if self.client.get_property_string("eof-reached").as_deref() == Some("yes") {
                    let _ = self.client.command(&["seek", "0", "absolute"]);
                }
                let _ = self.client.command_async(&["cycle", "pause"]);
                CommandOutcome::Handled
            }
            "set_pause" => {
                if let Some(paused) = args.get("paused").and_then(|v| v.as_bool()) {
                    let _ = self.client.set_property_flag("pause", paused);
                }
                CommandOutcome::Handled
            }
            "stop" => {
                let _ = self.client.command_async(&["stop"]);
                CommandOutcome::Handled
            }
            "seek" => {
                if let Some(pos) = args.get("seconds").and_then(|v| v.as_f64()) {
                    let mode = args
                        .get("mode")
                        .and_then(|v| v.as_str())
                        .unwrap_or("absolute");
                    let s = format!("{pos:.3}");
                    let _ = self.client.command_async(&["seek", &s, mode]);
                }
                CommandOutcome::Handled
            }
            "frame_step" => {
                let dir = args.get("dir").and_then(|v| v.as_i64()).unwrap_or(1);
                if dir >= 0 {
                    let _ = self.client.command_async(&["frame-step"]);
                } else {
                    let _ = self.client.command_async(&["frame-back-step"]);
                }
                CommandOutcome::Handled
            }
            "set_volume" => {
                if let Some(vol) = args.get("volume").and_then(|v| v.as_f64()) {
                    let clamped = vol.clamp(0.0, 150.0);
                    let _ = self.client.set_property_double("volume", clamped);
                    if clamped > 0.0
                        && self.client.get_property_string("mute").as_deref() == Some("yes")
                    {
                        let _ = self.client.set_property_flag("mute", false);
                    }
                    if args.get("show_osd").and_then(|v| v.as_bool()).unwrap_or(false) {
                        let msg = format!("{}: {}%", tr_sys("Volume"), clamped.round() as i32);
                        let _ = self.client.command_async(&["show-text", &msg]);
                    }
                }
                CommandOutcome::Handled
            }
            "add_volume" => {
                if let Some(delta) = args.get("delta").and_then(|v| v.as_f64()) {
                    let d = format!("{delta}");
                    let _ = self.client.command_async(&["add", "volume", &d]);
                }
                CommandOutcome::Handled
            }
            "toggle_mute" => {
                let _ = self.client.command_async(&["cycle", "mute"]);
                CommandOutcome::Handled
            }
            "playlist_prev" => {
                let count = self.client.get_property_i64("playlist-count").unwrap_or(0);
                let pos = self.client.get_property_i64("playlist-pos").unwrap_or(0);
                if count > 0 {
                    let next = (pos - 1).rem_euclid(count);
                    let _ = self.client.set_property_i64("playlist-pos", next);
                }
                CommandOutcome::Handled
            }
            "playlist_next" => {
                let count = self.client.get_property_i64("playlist-count").unwrap_or(0);
                let pos = self.client.get_property_i64("playlist-pos").unwrap_or(0);
                if count > 0 {
                    let next = (pos + 1).rem_euclid(count);
                    let _ = self.client.set_property_i64("playlist-pos", next);
                }
                CommandOutcome::Handled
            }
            "playlist_play" => {
                if let Some(idx) = args.get("index").and_then(|v| v.as_i64()) {
                    let _ = self.client.set_property_flag("pause", false);
                    let s = idx.to_string();
                    if let Err(e) = self.client.command_async(&["playlist-play-index", &s]) {
                        log::warn!("playlist-play-index {idx} failed: {e}");
                        let _ = self.client.set_property_i64("playlist-pos", idx);
                    }
                }
                CommandOutcome::Handled
            }
            "playlist_remove" => {
                if let Some(idx) = args.get("index").and_then(|v| v.as_i64()) {
                    let count = self.client.get_property_i64("playlist-count").unwrap_or(0);
                    let pos = self.client.get_property_i64("playlist-pos").unwrap_or(-1);
                    if idx > 0 && idx == count - 1 && idx == pos {
                        let _ = self.client.set_property_i64("playlist-pos", idx - 1);
                    }
                    let s = idx.to_string();
                    let _ = self.client.command(&["playlist-remove", &s]);
                    self.emit_playlist_snapshot();
                }
                CommandOutcome::Handled
            }
            "playlist_move" => {
                if let (Some(from), Some(to)) = (
                    args.get("from").and_then(|v| v.as_i64()),
                    args.get("to").and_then(|v| v.as_i64()),
                ) {
                    let f = from.to_string();
                    let t = to.to_string();
                    let _ = self.client.command(&["playlist-move", &f, &t]);
                    self.emit_playlist_snapshot();
                }
                CommandOutcome::Handled
            }
            "playlist_shuffle" => {
                let on = args.get("enabled").and_then(|v| v.as_bool()).unwrap_or(false);
                if on {
                    let _ = self.client.command(&["playlist-shuffle"]);
                } else {
                    let _ = self.client.command(&["playlist-unshuffle"]);
                }
                self.emit_playlist_snapshot();
                CommandOutcome::Handled
            }
            "refresh_playlist" => {
                self.emit_playlist_snapshot();
                CommandOutcome::Handled
            }
            "set_loop" => {
                if let Some(mode) = args.get("mode").and_then(|v| v.as_str()) {
                    match mode {
                        "playlist" => {
                            let _ = self.client.set_property_string("loop-file", "no");
                            let _ = self.client.set_property_string("loop-playlist", "inf");
                        }
                        "file" => {
                            let _ = self.client.set_property_string("loop-playlist", "no");
                            let _ = self.client.set_property_string("loop-file", "inf");
                        }
                        _ => {
                            let _ = self.client.set_property_string("loop-playlist", "no");
                            let _ = self.client.set_property_string("loop-file", "no");
                        }
                    }
                }
                CommandOutcome::Handled
            }
            "ab_loop" => {
                let clear = args.get("clear").and_then(|v| v.as_bool()).unwrap_or(false);
                if clear {
                    let _ = self.client.set_property_string("ab-loop-a", "no");
                    let _ = self.client.set_property_string("ab-loop-b", "no");
                } else {
                    let _ = self.client.command_async(&["ab-loop"]);
                }
                CommandOutcome::Handled
            }
            "set_track" => {
                let prop = args.get("prop").and_then(|v| v.as_str()).unwrap_or("");
                let val = args.get("value").and_then(|v| v.as_str()).unwrap_or("no");
                if !prop.is_empty() {
                    if prop == "sid" && val != "no" {
                        let _ = self.client.set_property_flag("sub-visibility", true);
                        if let Ok(id) = val.parse::<i64>() {
                            let pre = (id - 1).max(0).to_string();
                            let _ = self.client.set_property_string("sid", &pre);
                        }
                    }
                    let _ = self.client.set_property_string(prop, val);
                }
                CommandOutcome::Handled
            }
            "cycle_track" => {
                let prop = args.get("prop").and_then(|v| v.as_str()).unwrap_or("");
                let dir = args.get("dir").and_then(|v| v.as_str()).unwrap_or("up");
                if !prop.is_empty() {
                    let _ = self.client.command_async(&["cycle", prop, dir]);
                }
                CommandOutcome::Handled
            }
            "set_chapter" => {
                if let Some(ch) = args.get("index").and_then(|v| v.as_i64()) {
                    let _ = self.client.set_property_i64("chapter", ch);
                }
                CommandOutcome::Handled
            }
            "set_edition" => {
                if let Some(ed) = args.get("id").and_then(|v| v.as_i64()) {
                    let _ = self.client.set_property_i64("edition", ed);
                }
                CommandOutcome::Handled
            }
            "add_chapter" => {
                if let Some(delta) = args.get("delta").and_then(|v| v.as_i64()) {
                    let s = delta.to_string();
                    let _ = self.client.command_async(&["add", "chapter", &s]);
                }
                CommandOutcome::Handled
            }
            "show_text" => {
                if let Some(text) = args.get("text").and_then(|v| v.as_str()) {
                    if let Some(dur) = args.get("duration_ms").and_then(|v| v.as_i64()) {
                        let ds = dur.to_string();
                        let _ = self.client.command_async(&["show-text", text, &ds]);
                    } else {
                        let _ = self.client.command_async(&["show-text", text]);
                    }
                }
                CommandOutcome::Handled
            }
            "quit_window" => {
                let force_watch_later = args
                    .get("save_watch_later")
                    .and_then(|v| v.as_bool())
                    .unwrap_or(false);
                CommandOutcome::QuitRequested { force_watch_later }
            }
            "set_prop" => {
                if let Some(prop) = args.get("name").and_then(|v| v.as_str()) {
                    let res = match args.get("value") {
                        Some(JsonValue::String(s)) => self.client.set_property_string(prop, s),
                        Some(JsonValue::Bool(b)) => self.client.set_property_flag(prop, *b),
                        Some(JsonValue::Number(n)) => {
                            if let Some(i) = n.as_i64() {
                                self.client.set_property_i64(prop, i)
                            } else if let Some(f) = n.as_f64() {
                                self.client.set_property_double(prop, f)
                            } else {
                                Ok(())
                            }
                        }
                        _ => Ok(()),
                    };
                    if let Err(e) = res {
                        log::warn!("mpv set_prop {prop} failed: {e}");
                    }
                }
                CommandOutcome::Handled
            }
            "set_crop" => {
                let Some(target_ratio) = args.get("ratio").and_then(|v| v.as_f64()) else {
                    let _ = self.client.set_property_string("video-crop", "");
                    return CommandOutcome::Handled;
                };
                if target_ratio <= 0.0 {
                    let _ = self.client.set_property_string("video-crop", "");
                    return CommandOutcome::Handled;
                }
                let w = self.client.get_property_i64("video-params/w").unwrap_or(0) as f64;
                let h = self.client.get_property_i64("video-params/h").unwrap_or(0) as f64;
                if w > 0.0 && h > 0.0 {
                    let curr = w / h;
                    let (nw, nh) = if curr > target_ratio {
                        ((h * target_ratio) as i64, h as i64)
                    } else {
                        (w as i64, (w / target_ratio) as i64)
                    };
                    let crop = format!("{nw}x{nh}");
                    if let Err(e) = self.client.set_property_string("video-crop", &crop) {
                        log::warn!("mpv set video-crop={crop} failed: {e}");
                    }
                }
                CommandOutcome::Handled
            }
            "refresh_options" => {
                self.emit_options_snapshot();
                CommandOutcome::Handled
            }
            "toggle_flip_h" => {
                let p = self.paths.flip_h_shader.to_string_lossy().into_owned();
                let _ = self
                    .client
                    .command(&["change-list", "glsl-shaders", "toggle", &p]);
                self.emit_options_snapshot();
                CommandOutcome::Handled
            }
            "toggle_flip_v" => {
                let p = self.paths.flip_v_shader.to_string_lossy().into_owned();
                let _ = self
                    .client
                    .command(&["change-list", "glsl-shaders", "toggle", &p]);
                self.emit_options_snapshot();
                CommandOutcome::Handled
            }
            "reset_flip" => {
                let ph = self.paths.flip_h_shader.to_string_lossy().into_owned();
                let pv = self.paths.flip_v_shader.to_string_lossy().into_owned();
                let _ = self
                    .client
                    .command(&["change-list", "glsl-shaders", "remove", &ph]);
                let _ = self
                    .client
                    .command(&["change-list", "glsl-shaders", "remove", &pv]);
                self.emit_options_snapshot();
                CommandOutcome::Handled
            }
            "reset_all_options" => {
                let _ = self
                    .client
                    .set_property_string("video-aspect-override", "no");
                let _ = self.client.set_property_string("video-crop", "");
                let _ = self.client.set_property_i64("video-rotate", 0);
                let _ = self.client.set_property_double("video-zoom", 0.0);
                let _ = self.client.set_property_i64("contrast", 0);
                let _ = self.client.set_property_i64("brightness", 0);
                let _ = self.client.set_property_i64("gamma", 0);
                let _ = self.client.set_property_i64("saturation", 0);
                let _ = self.client.set_property_i64("hue", 0);
                let _ = self.client.set_property_double("sub-delay", 0.0);
                let _ = self.client.set_property_double("audio-delay", 0.0);
                let _ = self.client.set_property_double("speed", 1.0);
                let ph = self.paths.flip_h_shader.to_string_lossy().into_owned();
                let pv = self.paths.flip_v_shader.to_string_lossy().into_owned();
                let _ = self
                    .client
                    .command(&["change-list", "glsl-shaders", "remove", &ph]);
                let _ = self
                    .client
                    .command(&["change-list", "glsl-shaders", "remove", &pv]);
                self.emit_options_snapshot();
                CommandOutcome::Handled
            }
            "screenshot" => {
                let mode = args
                    .get("mode")
                    .and_then(|v| v.as_str())
                    .unwrap_or("subtitles");
                let _ = std::fs::create_dir_all(&self.paths.screenshot_dir);
                let _ = self.client.command_async(&["screenshot", mode]);
                (self.emit)("toast", json!({ "message": tr_sys("Screenshot Saved") }));
                CommandOutcome::Handled
            }
            "apply_settings" => {
                if let Ok(settings) = serde_json::from_value::<CineSettings>(args.clone()) {
                    self.apply_settings(&settings);
                    CommandOutcome::SettingsApplied(settings)
                } else {
                    CommandOutcome::Handled
                }
            }
            "save_session" => {
                let clear = args.get("clear").and_then(|v| v.as_bool()).unwrap_or(false);
                let close = args.get("close").and_then(|v| v.as_bool()).unwrap_or(false);
                self.save_session(clear);
                if clear {
                    let _ = self.client.command_async(&["stop"]);
                    CommandOutcome::Handled
                } else {
                    let _ = self.client.command(&["write-watch-later-config"]);
                    if close {
                        CommandOutcome::QuitRequested {
                            force_watch_later: true,
                        }
                    } else {
                        (self.emit)("toast", json!({ "message": tr_sys("Session Saved") }));
                        CommandOutcome::Handled
                    }
                }
            }
            "save_playlist" => {
                if let Some(dest) = args.get("dest").and_then(|v| v.as_str()) {
                    let items: Vec<(String, Option<String>)> = self
                        .client
                        .get_property_json("playlist")
                        .and_then(|v| v.as_array().cloned())
                        .unwrap_or_default()
                        .into_iter()
                        .filter_map(|item| {
                            let path = item.get("filename")?.as_str()?.to_owned();
                            let title = item
                                .get("title")
                                .and_then(|t| t.as_str())
                                .map(|t| t.to_owned());
                            Some((path, title))
                        })
                        .collect();
                    match write_m3u8_playlist(std::path::Path::new(dest), &items) {
                        Ok(()) => {
                            (self.emit)("toast", json!({ "message": tr_sys("Playlist Saved") }))
                        }
                        Err(e) => (self.emit)(
                            "toast",
                            json!({ "message": format!("{}: {e}", tr_sys("Save failed")) }),
                        ),
                    }
                }
                CommandOutcome::Handled
            }
            "mpv_cmd" => {
                if let Some(arr) = args.as_array() {
                    let owned: Vec<String> = arr
                        .iter()
                        .filter_map(|v| v.as_str().map(ToOwned::to_owned))
                        .collect();
                    let refs: Vec<&str> = owned.iter().map(String::as_str).collect();
                    if !refs.is_empty() {
                        let _ = self.client.command_async(&refs);
                    }
                }
                CommandOutcome::Handled
            }
            _ => CommandOutcome::Unhandled,
        }
    }

    /// Stops the background event thread and flushes watch-later state if configured.
    pub(super) fn shutdown(&mut self) {
        self.write_watch_later_if_needed(false);
        self.stop_flag.store(true, Ordering::SeqCst);
        self.client.wakeup();
        if let Some(handle) = self.event_thread.take() {
            let _ = handle.join();
        }
    }
}

impl Drop for MpvCore {
    fn drop(&mut self) {
        self.shutdown();
    }
}

/// Shared thumbnail-preview libmpv controller used across all 3 desktop platforms.
pub(super) struct ThumbCore {
    pub(super) client: Arc<MpvClient>,
    loaded_path: String,
    last_seek_at: Instant,
    stop_flag: Arc<AtomicBool>,
    event_thread: Option<JoinHandle<()>>,
}

impl ThumbCore {
    pub(super) fn new() -> Self {
        let client = Arc::new(
            create_thumb_mpv().expect("Failed to initialize thumbnail preview libmpv"),
        );

        let stop_flag = Arc::new(AtomicBool::new(false));
        let stop_c = Arc::clone(&stop_flag);
        let client_c = Arc::clone(&client);
        let event_thread = thread::Builder::new()
            .name("cine-thumb-mpv".to_owned())
            .spawn(move || {
                while !stop_c.load(Ordering::Relaxed) {
                    if matches!(client_c.wait_event(0.25), MpvEvent::Shutdown) {
                        break;
                    }
                }
            })
            .ok();

        Self {
            client,
            loaded_path: String::new(),
            last_seek_at: Instant::now()
                .checked_sub(Duration::from_secs(1))
                .unwrap_or_else(Instant::now),
            stop_flag,
            event_thread,
        }
    }

    pub(super) fn set_prop(&mut self, name: &str, value: Option<&JsonValue>) {
        match name {
            "mediaPath" => {
                let next = value
                    .and_then(|v| v.as_str())
                    .unwrap_or_default()
                    .to_owned();
                if next != self.loaded_path {
                    self.loaded_path = next.clone();
                    if next.is_empty() {
                        let _ = self.client.command_async(&["stop"]);
                    } else {
                        let _ = self.client.command_async(&["loadfile", &next, "replace"]);
                    }
                }
            }
            "seekTime" => {
                if let Some(t) = value.and_then(|v| v.as_f64())
                    && t.is_finite()
                    && !self.loaded_path.is_empty()
                {
                    let now = Instant::now();
                    if now.duration_since(self.last_seek_at) >= Duration::from_millis(60) {
                        self.last_seek_at = now;
                        let ts = format!("{t:.2}");
                        let _ = self
                            .client
                            .command_async(&["seek", &ts, "absolute+keyframes"]);
                    }
                }
            }
            _ => {}
        }
    }

    pub(super) fn command(&mut self, name: &str, args: &JsonValue) {
        if name == "seek"
            && let Some(t) = args.get("seconds").and_then(|v| v.as_f64())
            && !self.loaded_path.is_empty()
        {
            let ts = format!("{t:.2}");
            let _ = self
                .client
                .command_async(&["seek", &ts, "absolute+keyframes"]);
        }
    }

    pub(super) fn shutdown(&mut self) {
        self.stop_flag.store(true, Ordering::SeqCst);
        self.client.wakeup();
        if let Some(handle) = self.event_thread.take() {
            let _ = handle.join();
        }
    }
}

impl Drop for ThumbCore {
    fn drop(&mut self) {
        self.shutdown();
    }
}
