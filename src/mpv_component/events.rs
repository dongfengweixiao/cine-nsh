//! Cross-platform `libmpv` client configuration, background event-forwarding thread,
//! and platform helpers.

use std::{
    ffi::c_int,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    thread::{self, JoinHandle},
};

use nsh_core::JsonValue;
use serde_json::json;

use crate::{
    config::{APP_NAME, CinePaths, CineSettings, LoopMode},
    i18n::tr_sys,
    mpv_ffi::{
        MPV_FORMAT_DOUBLE, MPV_FORMAT_FLAG, MPV_FORMAT_INT64, MPV_FORMAT_NODE, MPV_FORMAT_STRING,
        MpvClient, MpvEvent,
    },
    shortcuts::INTERNAL_BINDINGS,
};

/// Platform-agnostic event sink wrapping `ComponentContext::emit`.
pub(super) type MpvEmitter = Arc<dyn Fn(&str, JsonValue) + Send + Sync>;

/// Returns the appropriate `hwdec` mode for the active rendering backend:
/// OpenGL zero-copy (`"auto"`) on Linux, copy-back (`"auto-copy"`) for SW render on Windows/macOS.
pub(super) fn hwdec_mode(enabled: bool) -> &'static str {
    if !enabled {
        return "no";
    }
    #[cfg(target_os = "linux")]
    {
        "auto"
    }
    #[cfg(not(target_os = "linux"))]
    {
        "auto-copy"
    }
}

pub(super) fn create_configured_mpv(
    paths: &CinePaths,
    s: &CineSettings,
) -> Result<MpvClient, String> {
    let mpv = MpvClient::create_uninitialized()?;

    let opts: Vec<(&str, String)> = vec![
        ("audio-client-name", APP_NAME.to_owned()),
        (
            "screenshot-directory",
            paths.screenshot_dir.to_string_lossy().into_owned(),
        ),
        ("screenshot-template", "cine_%n".to_owned()),
        ("config", "yes".to_owned()),
        ("config-dir", paths.config_dir.to_string_lossy().into_owned()),
        ("input-builtin-bindings", "no".to_owned()),
        ("input-vo-keyboard", "yes".to_owned()),
        ("cursor-autohide-fs-only", "yes".to_owned()),
        ("load-scripts", "yes".to_owned()),
        ("audio-display", "embedded-first".to_owned()),
        ("audio-file-auto", "fuzzy".to_owned()),
        ("alang", s.audio_languages.clone()),
        ("slang", s.subtitle_languages.clone()),
        ("sub-auto", "fuzzy".to_owned()),
        (
            "sub-file-paths",
            "sub:subs:subtitles:Sub:Subs:Subtitles:srt:srts:Srt:Srts".to_owned(),
        ),
        ("sub-border-size", "2".to_owned()),
        ("sub-color", s.subtitle_color.clone()),
        ("sub-scale", format!("{:.2}", s.subtitle_scale)),
        ("sub-font", s.subtitle_font.clone()),
        (
            "sub-border-style",
            if s.subtitle_bg {
                "background-box"
            } else {
                "outline-and-shadow"
            }
            .to_owned(),
        ),
        (
            "sub-shadow-offset",
            if s.subtitle_bg { "8" } else { "0.6" }.to_owned(),
        ),
        (
            "sub-back-color",
            if s.subtitle_bg {
                s.subtitle_bg_color.clone()
            } else {
                "#97000000".to_owned()
            },
        ),
        (
            "sub-border-color",
            if s.subtitle_bg {
                s.subtitle_bg_color.clone()
            } else {
                "#B6000000".to_owned()
            },
        ),
        (
            "sub-shadow-color",
            if s.subtitle_bg {
                s.subtitle_bg_color.clone()
            } else {
                "#97000000".to_owned()
            },
        ),
        ("sub-use-margins", "no".to_owned()),
        ("osd-font", "Adwaita Sans".to_owned()),
        ("osd-bold", "yes".to_owned()),
        ("osd-bar", "no".to_owned()),
        ("osd-blur", "1".to_owned()),
        ("osd-border-size", "1.5".to_owned()),
        ("osd-shadow-offset", "0.6".to_owned()),
        ("osd-border-color", "#BE000000".to_owned()),
        ("osd-shadow-color", "#1B000000".to_owned()),
        ("osd-margin-x", "66".to_owned()),
        ("osd-margin-y", "66".to_owned()),
        ("volume", s.volume.to_string()),
        ("volume-max", "150".to_owned()),
        ("keep-open", "yes".to_owned()),
        ("ytdl", "yes".to_owned()),
        ("ytdl-raw-options", "yes-playlist=".to_owned()),
        ("autocreate-playlist", "filter".to_owned()),
        (
            "save-position-on-quit",
            if s.save_video_position { "yes" } else { "no" }.to_owned(),
        ),
        ("save-watch-history", "yes".to_owned()),
        (
            "watch-history-path",
            paths.watch_history_jsonl.to_string_lossy().into_owned(),
        ),
        (
            "auto-window-resize",
            if s.auto_window_resize { "yes" } else { "no" }.to_owned(),
        ),
        ("hwdec", hwdec_mode(s.hwdec).to_owned()),
    ];

    for (k, v) in opts {
        if let Err(e) = mpv.set_option_string(k, &v) {
            log::debug!("mpv option {k}={v} ignored: {e}");
        }
    }

    mpv.initialize()?;

    // Enforce libmpv rendering AFTER `mpv.initialize()` so user `mpv.conf` cannot break video output.
    let _ = mpv.set_property_string("vo", "libmpv");
    let _ = mpv.set_property_flag("osc", false);
    let _ = mpv.set_property_flag("load-console", false);

    for opt in ["vid", "aid", "volume", "sub-scale", "ab-loop-a", "ab-loop-b"] {
        let _ = mpv.command(&["change-list", "watch-later-options", "remove", opt]);
    }

    if s.normalize_volume {
        let _ = mpv.command_async(&["af", "add", "@cine_loudnorm:lavfi=[loudnorm=I=-20]"]);
    }

    match s.loop_state {
        LoopMode::Playlist => {
            let _ = mpv.set_property_string("loop-playlist", "inf");
        }
        LoopMode::File => {
            let _ = mpv.set_property_string("loop-file", "inf");
        }
        LoopMode::Off => {}
    }

    let mem_bindings = format!("memory://{INTERNAL_BINDINGS}");
    let _ = mpv.command(&["load-input-conf", &mem_bindings]);
    let input_conf = paths.input_conf.to_string_lossy().into_owned();
    let _ = mpv.command(&["load-input-conf", &input_conf]);

    Ok(mpv)
}

pub(super) fn create_thumb_mpv() -> Result<MpvClient, String> {
    let mpv = MpvClient::create_uninitialized()?;
    let opts: &[(&str, &str)] = &[
        ("vo", "libmpv"),
        ("sub", "no"),
        ("audio", "no"),
        ("ao", "null"),
        ("hwdec", hwdec_mode(true)),
        ("ytdl", "no"),
        ("config", "no"),
        ("osc", "no"),
        ("terminal", "no"),
        ("load-scripts", "no"),
        ("msg-level", "all=no"),
        ("vd-lavc-threads", "2"),
        ("vd-lavc-fast", "yes"),
        ("vd-lavc-skiploopfilter", "all"),
        ("vd-lavc-software-fallback", "1"),
        ("sws-scaler", "fast-bilinear"),
        ("demuxer-readahead-secs", "0"),
        ("demuxer-max-bytes", "128KiB"),
        ("hr-seek", "no"),
        ("pause", "yes"),
        ("load-osd-console", "no"),
        ("load-stats-overlay", "no"),
        ("load-auto-profiles", "no"),
        ("really-quiet", "yes"),
        ("dither", "no"),
        ("linear-downscaling", "no"),
        ("sigmoid-upscaling", "no"),
        ("hdr-compute-peak", "no"),
        ("allow-delayed-peak-detect", "yes"),
        ("video-zoom", "0.01"),
    ];
    for &(k, v) in opts {
        let _ = mpv.set_option_string(k, v);
    }
    mpv.initialize()?;
    Ok(mpv)
}

pub(super) fn spawn_event_loop(
    client: Arc<MpvClient>,
    emit: MpvEmitter,
    stop: Arc<AtomicBool>,
    paths: CinePaths,
) -> JoinHandle<()> {
    let observed: &[(&str, c_int)] = &[
        ("idle-active", MPV_FORMAT_FLAG),
        ("pause", MPV_FORMAT_FLAG),
        ("eof-reached", MPV_FORMAT_FLAG),
        ("paused-for-cache", MPV_FORMAT_FLAG),
        ("time-pos", MPV_FORMAT_DOUBLE),
        ("duration", MPV_FORMAT_DOUBLE),
        ("volume", MPV_FORMAT_DOUBLE),
        ("mute", MPV_FORMAT_FLAG),
        ("speed", MPV_FORMAT_DOUBLE),
        ("media-title", MPV_FORMAT_STRING),
        ("filename", MPV_FORMAT_STRING),
        ("path", MPV_FORMAT_STRING),
        ("playlist-pos", MPV_FORMAT_INT64),
        ("playlist-count", MPV_FORMAT_INT64),
        ("playlist", MPV_FORMAT_NODE),
        ("track-list", MPV_FORMAT_NODE),
        ("chapter-list", MPV_FORMAT_NODE),
        ("chapter", MPV_FORMAT_INT64),
        ("edition-list", MPV_FORMAT_NODE),
        ("current-edition", MPV_FORMAT_INT64),
        ("loop-file", MPV_FORMAT_STRING),
        ("loop-playlist", MPV_FORMAT_STRING),
        ("ab-loop-a", MPV_FORMAT_STRING),
        ("ab-loop-b", MPV_FORMAT_STRING),
        ("sub-visibility", MPV_FORMAT_FLAG),
        ("video-params/w", MPV_FORMAT_INT64),
        ("video-params/h", MPV_FORMAT_INT64),
        ("video-params/rotate", MPV_FORMAT_INT64),
        ("video-out-params/dw", MPV_FORMAT_INT64),
        ("video-out-params/dh", MPV_FORMAT_INT64),
        ("video-aspect-override", MPV_FORMAT_DOUBLE),
        ("video-crop", MPV_FORMAT_STRING),
        ("video-rotate", MPV_FORMAT_INT64),
        ("video-zoom", MPV_FORMAT_DOUBLE),
        ("contrast", MPV_FORMAT_INT64),
        ("brightness", MPV_FORMAT_INT64),
        ("gamma", MPV_FORMAT_INT64),
        ("saturation", MPV_FORMAT_INT64),
        ("hue", MPV_FORMAT_INT64),
        ("sub-delay", MPV_FORMAT_DOUBLE),
        ("audio-delay", MPV_FORMAT_DOUBLE),
        ("glsl-shaders", MPV_FORMAT_NODE),
        ("vid", MPV_FORMAT_STRING),
        ("aid", MPV_FORMAT_STRING),
        ("sid", MPV_FORMAT_STRING),
        ("secondary-sid", MPV_FORMAT_STRING),
        ("current-tracks/video/albumart", MPV_FORMAT_FLAG),
        ("vo", MPV_FORMAT_STRING),
    ];

    for (prop, fmt) in observed {
        let _ = client.observe_property(prop, *fmt);
    }

    let flip_h_str = paths.flip_h_shader.to_string_lossy().into_owned();
    let flip_v_str = paths.flip_v_shader.to_string_lossy().into_owned();

    thread::Builder::new()
        .name("cine-mpv-events".to_owned())
        .spawn(move || {
            let mut last_time_emit = std::time::Instant::now()
                .checked_sub(std::time::Duration::from_secs(1))
                .unwrap_or_else(std::time::Instant::now);
            let mut consecutive_errors: u32 = 0;

            while !stop.load(Ordering::Relaxed) {
                match client.wait_event(0.25) {
                    MpvEvent::None => {}
                    MpvEvent::Shutdown => {
                        emit("shutdown", json!({}));
                        break;
                    }
                    MpvEvent::StartFile => {
                        emit("loading", json!({ "loading": true }));
                    }
                    MpvEvent::FileLoaded => {
                        consecutive_errors = 0;
                        let _ = client.set_property_string("ab-loop-a", "no");
                        let _ = client.set_property_string("ab-loop-b", "no");
                        emit("loading", json!({ "loading": false }));
                        emit("file_loaded", json!({}));
                    }
                    MpvEvent::Idle => {
                        consecutive_errors = 0;
                        emit("prop", json!({ "name": "idle-active", "value": true }));
                    }
                    MpvEvent::EndFile { reason, error } => {
                        emit("loading", json!({ "loading": false }));
                        if error < 0 {
                            consecutive_errors = consecutive_errors.saturating_add(1);
                            let detail = crate::mpv_ffi::error_string(error);
                            let msg = format!("{}: {detail}", tr_sys("File Error"));
                            emit(
                                "error",
                                json!({ "reason": reason, "error": error, "message": msg }),
                            );
                            if consecutive_errors >= 20 {
                                consecutive_errors = 0;
                                let _ = client.command_async(&["stop"]);
                            }
                        }
                    }
                    MpvEvent::PropertyChange { name, value } => {
                        if name == "vo" && value.as_str() != Some("libmpv") {
                            let _ = client.set_property_string("vo", "libmpv");
                            continue;
                        }
                        if name == "time-pos" {
                            let now = std::time::Instant::now();
                            if now.duration_since(last_time_emit)
                                < std::time::Duration::from_millis(100)
                            {
                                continue;
                            }
                            last_time_emit = now;
                        }

                        if name == "video-zoom"
                            && let Some(z) = value.as_f64()
                            && (z * 100.0).round() == 0.0
                        {
                            let _ = client.set_property_double("video-align-x", 0.0);
                            let _ = client.set_property_double("video-align-y", 0.0);
                        }

                        if name == "glsl-shaders" {
                            let shaders = value.as_array().cloned().unwrap_or_default();
                            let flip_h = shaders
                                .iter()
                                .any(|s| s.as_str() == Some(flip_h_str.as_str()));
                            let flip_v = shaders
                                .iter()
                                .any(|s| s.as_str() == Some(flip_v_str.as_str()));
                            emit("flip_state", json!({ "h": flip_h, "v": flip_v }));
                            continue;
                        }

                        emit("prop", json!({ "name": name, "value": value }));
                    }
                    _ => {}
                }
            }
        })
        .expect("Failed to spawn mpv event thread")
}

/// Resolves PostScript/Full font name using `fc-match --brief` (Linux fontconfig).
#[cfg(target_os = "linux")]
pub(super) fn resolve_font_name_via_fc_match(name: &str, style: &str) -> Option<String> {
    let output = std::process::Command::new("fc-match")
        .args(["--brief", &format!("{name}:style={style}")])
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    let stdout = String::from_utf8_lossy(&output.stdout);
    let mut ps_names = Vec::new();
    let mut full_names = Vec::new();
    let mut font_formats = Vec::new();
    for line in stdout.lines() {
        let Some((key, val)) = line.split_once(':') else {
            continue;
        };
        let quoted = extract_quoted_tokens(val);
        match key.trim() {
            "postscriptname" => ps_names.extend(quoted),
            "fullname" => full_names.extend(quoted),
            "fontformat" => font_formats.extend(quoted),
            _ => {}
        }
    }
    if !ps_names.is_empty() && font_formats.iter().any(|f| f == "CFF") {
        return Some(ps_names[0].clone());
    }
    full_names.pop()
}

#[cfg(target_os = "linux")]
fn extract_quoted_tokens(s: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut chars = s.chars();
    while let Some(c) = chars.next() {
        if c == '"' {
            let mut tok = String::new();
            while let Some(ch) = chars.next() {
                if ch == '\\' {
                    if let Some(esc) = chars.next() {
                        tok.push(esc);
                    }
                } else if ch == '"' {
                    break;
                } else {
                    tok.push(ch);
                }
            }
            out.push(tok);
        }
    }
    out
}
