//! `nsh-platform-linux` `NativeComponent` hosting `gtk4::GLArea` + `libmpv` OpenGL renderer.
//!
//! Registered under `"cine/mpv"` so the pure-Rust NSH UI renders video via `native("cine/mpv")`,
//! drives playback through `ElementRef::command(...)`, and receives live reactive updates via
//! `on_native_event(...)`.

use std::{
    cell::RefCell,
    collections::HashMap,
    rc::Rc,
    sync::{
        Arc, Once,
        atomic::{AtomicBool, AtomicU64, Ordering},
    },
    thread::{self, JoinHandle},
};

static NEXT_AREA_ID: AtomicU64 = AtomicU64::new(1);
static WINDOW_CONTROLS_CSS_ONCE: Once = Once::new();

/// Overrides NSH's default `windowcontrols button:hover` rectangular highlight so GTK's
/// native minimize/maximize/close controls render a single clean Libadwaita-style circle
/// matching Cine's custom title bar.
const WINDOW_CONTROLS_CSS: &str = "
windowcontrols.nsh-on-dark button,
windowcontrols.nsh-on-dark button:hover,
windowcontrols.nsh-on-dark button:active,
windowcontrols.nsh-on-dark button:focus,
windowcontrols.nsh-on-dark button:backdrop,
windowcontrols.nsh-on-light button,
windowcontrols.nsh-on-light button:hover,
windowcontrols.nsh-on-light button:active,
windowcontrols.nsh-on-light button:focus,
windowcontrols.nsh-on-light button:backdrop {
  background-color: transparent;
  background-image: none;
  border: none;
  box-shadow: none;
  outline: none;
  border-radius: 9999px;
}

windowcontrols.nsh-on-dark button > image,
windowcontrols.nsh-on-light button > image {
  color: #e5e5e5;
  background-color: rgba(255, 255, 255, 0.08);
  background-image: none;
  border: none;
  box-shadow: none;
  border-radius: 9999px;
  min-width: 24px;
  min-height: 24px;
  padding: 0;
  transition: background-color 150ms ease;
}

windowcontrols.nsh-on-dark button:hover > image,
windowcontrols.nsh-on-light button:hover > image {
  color: #ffffff;
  background-color: rgba(255, 255, 255, 0.18);
}

windowcontrols.nsh-on-dark button:active > image,
windowcontrols.nsh-on-light button:active > image {
  color: #ffffff;
  background-color: rgba(255, 255, 255, 0.26);
}

windowcontrols.nsh-on-dark button:backdrop > image,
windowcontrols.nsh-on-light button:backdrop > image {
  opacity: 0.65;
}
";

fn install_window_controls_css() {
    WINDOW_CONTROLS_CSS_ONCE.call_once(|| {
        if let Some(display) = gtk::gdk::Display::default() {
            let provider = gtk::CssProvider::new();
            provider.load_from_string(WINDOW_CONTROLS_CSS);
            gtk::style_context_add_provider_for_display(
                &display,
                &provider,
                gtk::STYLE_PROVIDER_PRIORITY_USER,
            );
        }
    });
}

thread_local! {
    static GL_AREAS: RefCell<HashMap<u64, glib::WeakRef<gtk::GLArea>>> =
        RefCell::new(HashMap::new());
}

use gtk4::{self as gtk, glib, prelude::*};
use nsh_core::JsonValue;
use nsh_platform_linux::{ComponentContext, Components, NativeComponent};
use serde_json::json;

use crate::{
    config::{CinePaths, CineSettings, LoopMode, write_m3u8_playlist},
    i18n::tr_sys,
    mpv_ffi::{
        MPV_FORMAT_DOUBLE, MPV_FORMAT_FLAG, MPV_FORMAT_INT64, MPV_FORMAT_NODE, MPV_FORMAT_STRING,
        MpvClient, MpvEvent, MpvRenderContext, resolve_gdk_display_handle,
    },
    shortcuts::INTERNAL_BINDINGS,
};

pub const MPV_COMPONENT_NAME: &str = "cine/mpv";

/// Registers the `"cine/mpv"` native video renderer with an NSH Linux view's component registry.
pub fn register_mpv_component(components: &Components, initial_files: Vec<String>) {
    let initial = Arc::new(std::sync::Mutex::new(Some(initial_files)));
    components.register(
        MPV_COMPONENT_NAME,
        Rc::new(move |ctx: ComponentContext| {
            let files = initial
                .lock()
                .ok()
                .and_then(|mut g| g.take())
                .unwrap_or_default();
            Box::new(MpvVideoComponent::new(ctx, files))
        }),
    );
}

pub struct MpvVideoComponent {
    offload: gtk::GraphicsOffload,
    gl_area: gtk::GLArea,
    client: Arc<MpvClient>,
    render_ctx: Rc<RefCell<Option<MpvRenderContext>>>,
    paths: CinePaths,
    ctx: ComponentContext,
    stop_flag: Arc<AtomicBool>,
    event_thread: Option<JoinHandle<()>>,
}

impl MpvVideoComponent {
    fn new(ctx: ComponentContext, initial_files: Vec<String>) -> Self {
        install_window_controls_css();

        let paths = CinePaths::resolve();
        let settings = CineSettings::load(&paths);

        let client = Arc::new(
            create_configured_mpv(&paths, &settings).expect("Failed to initialize libmpv"),
        );

        let gl_area = gtk::GLArea::new();
        gl_area.set_hexpand(true);
        gl_area.set_vexpand(true);
        gl_area.set_auto_render(false);
        gl_area.set_can_target(false);

        let offload = gtk::GraphicsOffload::new(Some(&gl_area));
        offload.set_can_target(false);
        offload.set_enabled(if settings.graphics_offload {
            gtk::GraphicsOffloadEnabled::Enabled
        } else {
            gtk::GraphicsOffloadEnabled::Disabled
        });

        let render_ctx: Rc<RefCell<Option<MpvRenderContext>>> = Rc::new(RefCell::new(None));

        // Realize: attach libmpv OpenGL render context to GLArea's GL context.
        {
            let client_ref = Arc::clone(&client);
            let render_ctx_ref = Rc::clone(&render_ctx);
            let ctx_ready = ctx.clone();
            let initial_files_clone = initial_files.clone();
            let restore_session = settings.save_session && initial_files.is_empty();
            let session_path = paths.last_playlist_file.clone();

            gl_area.connect_realize(move |area| {
                area.make_current();
                if let Some(err) = area.error() {
                    log::error!("GLArea realize error: {err}");
                    ctx_ready.emit("error", json!({ "message": err.to_string() }));
                    return;
                }

                let display_handle = gtk::gdk::Display::default()
                    .map(|d| resolve_gdk_display_handle(&d))
                    .unwrap_or(crate::mpv_ffi::DisplayHandle::None);

                let area_id = NEXT_AREA_ID.fetch_add(1, Ordering::Relaxed);
                let weak_area = area.downgrade();
                GL_AREAS.with(|map| {
                    map.borrow_mut().insert(area_id, weak_area);
                });
                let render_queued = Arc::new(AtomicBool::new(false));
                let rq = Arc::clone(&render_queued);
                match MpvRenderContext::create(Arc::clone(&client_ref), display_handle, move || {
                    if rq.swap(true, Ordering::AcqRel) {
                        return;
                    }
                    let rq_inner = Arc::clone(&rq);
                    glib::idle_add_once(move || {
                        rq_inner.store(false, Ordering::Release);
                        GL_AREAS.with(|map| {
                            let mut map = map.borrow_mut();
                            if let Some(weak) = map.get(&area_id) {
                                if let Some(area) = weak.upgrade() {
                                    area.queue_render();
                                } else {
                                    map.remove(&area_id);
                                }
                            }
                        });
                    });
                }) {
                    Ok(rctx) => {
                        *render_ctx_ref.borrow_mut() = Some(rctx);
                        ctx_ready.emit("ready", json!({ "ok": true }));

                        if !initial_files_clone.is_empty() {
                            for (idx, file) in initial_files_clone.iter().enumerate() {
                                let mode = if idx == 0 { "replace" } else { "append-play" };
                                let _ = client_ref.command_async(&["loadfile", file, mode]);
                            }
                        } else if restore_session
                            && session_path.exists()
                            && std::fs::metadata(&session_path).is_ok_and(|m| m.len() > 0)
                        {
                            let p = session_path.to_string_lossy().into_owned();
                            let _ = client_ref.command_async(&["loadfile", &p, "replace"]);
                            ctx_ready.emit("toast", json!({ "message": "Session Restored" }));
                        }
                    }
                    Err(e) => {
                        log::error!("Failed to create mpv OpenGL render context: {e}");
                        ctx_ready.emit("error", json!({ "message": e }));
                    }
                }
            });
        }

        // Render: paint latest mpv frame into GLArea's bound FBO.
        {
            let render_ctx_ref = Rc::clone(&render_ctx);
            gl_area.connect_render(move |area, _gl_ctx| {
                let scale = area.scale_factor().max(1);
                let w = area.width() * scale;
                let h = area.height() * scale;
                if let Some(rctx) = render_ctx_ref.borrow().as_ref() {
                    rctx.render(w, h);
                }
                glib::Propagation::Stop
            });
        }

        // Unrealize: release OpenGL render context while GL context is still current.
        {
            let render_ctx_ref = Rc::clone(&render_ctx);
            gl_area.connect_unrealize(move |area| {
                area.make_current();
                render_ctx_ref.borrow_mut().take();
            });
        }

        // Start mpv property observer & event forwarding thread.
        let stop_flag = Arc::new(AtomicBool::new(false));
        let event_thread = spawn_event_loop(
            Arc::clone(&client),
            ctx.clone(),
            Arc::clone(&stop_flag),
            paths.clone(),
        );

        Self {
            offload,
            gl_area,
            client,
            render_ctx,
            paths,
            ctx,
            stop_flag,
            event_thread: Some(event_thread),
        }
    }

    fn apply_settings(&self, s: &CineSettings) {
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
            .set_property_string("hwdec", if s.hwdec { "auto" } else { "no" });

        if s.normalize_volume {
            let _ = self
                .client
                .command_async(&["af", "add", "@cine_loudnorm:lavfi=[loudnorm=I=-20]"]);
        } else {
            let _ = self
                .client
                .command_async(&["af", "remove", "@cine_loudnorm"]);
        }

        self.offload.set_enabled(if s.graphics_offload {
            gtk::GraphicsOffloadEnabled::Enabled
        } else {
            gtk::GraphicsOffloadEnabled::Disabled
        });
    }

    fn emit_playlist_snapshot(&self) {
        if let Some(pl) = self.client.get_property_json("playlist") {
            self.ctx
                .emit("prop", json!({ "name": "playlist", "value": pl }));
        }
        if let Some(pos) = self.client.get_property_i64("playlist-pos") {
            self.ctx
                .emit("prop", json!({ "name": "playlist-pos", "value": pos }));
        }
        if let Some(cnt) = self.client.get_property_i64("playlist-count") {
            self.ctx
                .emit("prop", json!({ "name": "playlist-count", "value": cnt }));
        }
    }

    fn emit_options_snapshot(&self) {
        if let Some(v) = self.client.get_property_double("video-aspect-override") {
            self.ctx
                .emit("prop", json!({ "name": "video-aspect-override", "value": v }));
        }
        let crop = self
            .client
            .get_property_string("video-crop")
            .unwrap_or_default();
        self.ctx
            .emit("prop", json!({ "name": "video-crop", "value": crop }));

        for int_prop in [
            "video-rotate",
            "contrast",
            "brightness",
            "gamma",
            "saturation",
            "hue",
        ] {
            if let Some(v) = self.client.get_property_i64(int_prop) {
                self.ctx
                    .emit("prop", json!({ "name": int_prop, "value": v }));
            }
        }
        for dbl_prop in ["video-zoom", "sub-delay", "audio-delay", "speed"] {
            if let Some(v) = self.client.get_property_double(dbl_prop) {
                self.ctx
                    .emit("prop", json!({ "name": dbl_prop, "value": v }));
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
        self.ctx
            .emit("flip_state", json!({ "h": flip_h, "v": flip_v }));
    }

    fn save_session(&self, clear: bool) {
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
}

impl NativeComponent for MpvVideoComponent {
    fn widget(&self) -> gtk::Widget {
        self.offload.clone().upcast()
    }

    fn set_prop(&mut self, name: &str, value: Option<&JsonValue>) {
        if name == "graphicsOffload"
            && let Some(enabled) = value.and_then(|v| v.as_bool())
        {
            self.offload.set_enabled(if enabled {
                gtk::GraphicsOffloadEnabled::Enabled
            } else {
                gtk::GraphicsOffloadEnabled::Disabled
            });
        }
    }

    fn command(&mut self, name: &str, args: &JsonValue) {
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
            }
            "add_sub" => {
                if let Some(path) = args.get("path").and_then(|v| v.as_str()) {
                    let _ = self.client.command_async(&["sub-add", path, "select"]);
                }
            }
            "add_audio" => {
                if let Some(path) = args.get("path").and_then(|v| v.as_str()) {
                    let _ = self.client.command_async(&["audio-add", path, "select"]);
                }
            }
            "cycle_pause" => {
                let _ = self.client.command_async(&["cycle", "pause"]);
            }
            "set_pause" => {
                if let Some(paused) = args.get("paused").and_then(|v| v.as_bool()) {
                    let _ = self.client.set_property_flag("pause", paused);
                }
            }
            "stop" => {
                let _ = self.client.command_async(&["stop"]);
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
            }
            "frame_step" => {
                let dir = args.get("dir").and_then(|v| v.as_i64()).unwrap_or(1);
                if dir >= 0 {
                    let _ = self.client.command_async(&["frame-step"]);
                } else {
                    let _ = self.client.command_async(&["frame-back-step"]);
                }
            }
            "set_volume" => {
                if let Some(vol) = args.get("volume").and_then(|v| v.as_f64()) {
                    let clamped = vol.clamp(0.0, 150.0);
                    let _ = self.client.set_property_double("volume", clamped);
                }
            }
            "add_volume" => {
                if let Some(delta) = args.get("delta").and_then(|v| v.as_f64()) {
                    let d = format!("{delta}");
                    let _ = self.client.command_async(&["add", "volume", &d]);
                }
            }
            "toggle_mute" => {
                let _ = self.client.command_async(&["cycle", "mute"]);
            }
            "playlist_prev" => {
                let _ = self.client.command_async(&["playlist-prev", "weak"]);
            }
            "playlist_next" => {
                let _ = self.client.command_async(&["playlist-next", "weak"]);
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
            }
            "playlist_remove" => {
                if let Some(idx) = args.get("index").and_then(|v| v.as_i64()) {
                    // Match original Cine: when removing the last item while it is playing,
                    // switch playback to the previous item first so mpv does not go idle.
                    let count = self.client.get_property_i64("playlist-count").unwrap_or(0);
                    let pos = self.client.get_property_i64("playlist-pos").unwrap_or(-1);
                    if idx > 0 && idx == count - 1 && idx == pos {
                        let _ = self.client.set_property_i64("playlist-pos", idx - 1);
                    }
                    let s = idx.to_string();
                    let _ = self.client.command(&["playlist-remove", &s]);
                    self.emit_playlist_snapshot();
                }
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
            }
            "playlist_shuffle" => {
                let on = args.get("enabled").and_then(|v| v.as_bool()).unwrap_or(false);
                if on {
                    let _ = self.client.command(&["playlist-shuffle"]);
                } else {
                    let _ = self.client.command(&["playlist-unshuffle"]);
                }
                self.emit_playlist_snapshot();
            }
            "refresh_playlist" => {
                self.emit_playlist_snapshot();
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
            }
            "ab_loop" => {
                let _ = self.client.command_async(&["ab-loop"]);
            }
            "set_track" => {
                let prop = args.get("prop").and_then(|v| v.as_str()).unwrap_or("");
                let val = args.get("value").and_then(|v| v.as_str()).unwrap_or("no");
                if !prop.is_empty() {
                    let _ = self.client.set_property_string(prop, val);
                }
            }
            "cycle_track" => {
                let prop = args.get("prop").and_then(|v| v.as_str()).unwrap_or("");
                let dir = args.get("dir").and_then(|v| v.as_str()).unwrap_or("up");
                if !prop.is_empty() {
                    let _ = self.client.command_async(&["cycle", prop, dir]);
                }
            }
            "set_chapter" => {
                if let Some(ch) = args.get("index").and_then(|v| v.as_i64()) {
                    let _ = self.client.set_property_i64("chapter", ch);
                }
            }
            "add_chapter" => {
                if let Some(delta) = args.get("delta").and_then(|v| v.as_i64()) {
                    let s = delta.to_string();
                    let _ = self.client.command_async(&["add", "chapter", &s]);
                }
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
            }
            "set_crop" => {
                // Match original Cine `options.py:_on_crop_changed`: query live video-params/w & h.
                let Some(target_ratio) = args.get("ratio").and_then(|v| v.as_f64()) else {
                    let _ = self.client.set_property_string("video-crop", "");
                    return;
                };
                if target_ratio <= 0.0 {
                    let _ = self.client.set_property_string("video-crop", "");
                    return;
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
            }
            "refresh_options" => {
                self.emit_options_snapshot();
            }
            "toggle_flip_h" => {
                let p = self.paths.flip_h_shader.to_string_lossy().into_owned();
                let _ = self
                    .client
                    .command(&["change-list", "glsl-shaders", "toggle", &p]);
                self.emit_options_snapshot();
            }
            "toggle_flip_v" => {
                let p = self.paths.flip_v_shader.to_string_lossy().into_owned();
                let _ = self
                    .client
                    .command(&["change-list", "glsl-shaders", "toggle", &p]);
                self.emit_options_snapshot();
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
            }
            "reset_all_options" => {
                let _ = self.client.set_property_string("video-aspect-override", "no");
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
            }
            "screenshot" => {
                let mode = args
                    .get("mode")
                    .and_then(|v| v.as_str())
                    .unwrap_or("subtitles");
                let _ = std::fs::create_dir_all(&self.paths.screenshot_dir);
                let _ = self.client.command_async(&["screenshot", mode]);
                self.ctx
                    .emit("toast", json!({ "message": tr_sys("Screenshot Saved") }));
            }
            "apply_settings" => {
                if let Ok(settings) = serde_json::from_value::<CineSettings>(args.clone()) {
                    self.apply_settings(&settings);
                }
            }
            "save_session" => {
                let clear = args.get("clear").and_then(|v| v.as_bool()).unwrap_or(false);
                self.save_session(clear);
                if clear {
                    let _ = self.client.command_async(&["stop"]);
                    self.ctx
                        .emit("toast", json!({ "message": tr_sys("Session Cleared") }));
                } else {
                    self.ctx
                        .emit("toast", json!({ "message": tr_sys("Session Saved") }));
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
                        Ok(()) => self
                            .ctx
                            .emit("toast", json!({ "message": tr_sys("Playlist Saved") })),
                        Err(e) => self.ctx.emit(
                            "toast",
                            json!({ "message": format!("{}: {e}", tr_sys("Save failed")) }),
                        ),
                    }
                }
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
            }
            _ => {
                log::debug!("Unknown mpv command: {name}");
            }
        }
    }
}

impl Drop for MpvVideoComponent {
    fn drop(&mut self) {
        self.stop_flag.store(true, Ordering::SeqCst);
        self.client.wakeup();
        if let Some(handle) = self.event_thread.take() {
            let _ = handle.join();
        }
        // Release GL render context before mpv_handle terminates.
        if self.gl_area.is_realized() {
            self.gl_area.make_current();
        }
        self.render_ctx.borrow_mut().take();
    }
}

fn create_configured_mpv(paths: &CinePaths, s: &CineSettings) -> Result<MpvClient, String> {
    let mpv = MpvClient::create_uninitialized()?;

    let opts: Vec<(&str, String)> = vec![
        ("audio-client-name", "Cine".to_owned()),
        (
            "screenshot-directory",
            paths.screenshot_dir.to_string_lossy().into_owned(),
        ),
        ("screenshot-template", "cine_%n".to_owned()),
        ("config", "yes".to_owned()),
        ("config-dir", paths.config_dir.to_string_lossy().into_owned()),
        ("input-default-bindings", "no".to_owned()),
        ("input-vo-keyboard", "yes".to_owned()),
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
        ("hwdec", if s.hwdec { "auto" } else { "no" }.to_owned()),
        ("vo", "libmpv".to_owned()),
        ("osc", "no".to_owned()),
        ("load-console", "no".to_owned()),
    ];

    for (k, v) in opts {
        if let Err(e) = mpv.set_option_string(k, &v) {
            log::debug!("mpv option {k}={v} ignored: {e}");
        }
    }

    mpv.initialize()?;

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

fn spawn_event_loop(
    client: Arc<MpvClient>,
    ctx: ComponentContext,
    stop: Arc<AtomicBool>,
    paths: CinePaths,
) -> JoinHandle<()> {
    let observed: &[(&str, libc::c_int)] = &[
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
        ("loop-file", MPV_FORMAT_STRING),
        ("loop-playlist", MPV_FORMAT_STRING),
        ("ab-loop-a", MPV_FORMAT_STRING),
        ("ab-loop-b", MPV_FORMAT_STRING),
        ("sub-visibility", MPV_FORMAT_FLAG),
        ("video-params/w", MPV_FORMAT_INT64),
        ("video-params/h", MPV_FORMAT_INT64),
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

            while !stop.load(Ordering::Relaxed) {
                match client.wait_event(0.25) {
                    MpvEvent::None => {}
                    MpvEvent::Shutdown => break,
                    MpvEvent::StartFile => {
                        ctx.emit("loading", json!({ "loading": true }));
                    }
                    MpvEvent::FileLoaded => {
                        ctx.emit("loading", json!({ "loading": false }));
                        ctx.emit("file_loaded", json!({}));
                    }
                    MpvEvent::Idle => {
                        ctx.emit("prop", json!({ "name": "idle-active", "value": true }));
                    }
                    MpvEvent::EndFile { reason, error } => {
                        if error < 0 {
                            ctx.emit(
                                "error",
                                json!({ "reason": reason, "error": error, "message": tr_sys("Playback error") }),
                            );
                        }
                    }
                    MpvEvent::PropertyChange { name, value } => {
                        // Throttle high-frequency time-pos updates to ~10 Hz to keep NSH layout crisp.
                        if name == "time-pos" {
                            let now = std::time::Instant::now();
                            if now.duration_since(last_time_emit)
                                < std::time::Duration::from_millis(100)
                            {
                                continue;
                            }
                            last_time_emit = now;
                        }

                        if name == "glsl-shaders" {
                            let shaders = value.as_array().cloned().unwrap_or_default();
                            let flip_h = shaders
                                .iter()
                                .any(|s| s.as_str() == Some(flip_h_str.as_str()));
                            let flip_v = shaders
                                .iter()
                                .any(|s| s.as_str() == Some(flip_v_str.as_str()));
                            ctx.emit("flip_state", json!({ "h": flip_h, "v": flip_v }));
                            continue;
                        }

                        ctx.emit("prop", json!({ "name": name, "value": value }));
                    }
                    _ => {}
                }
            }
        })
        .expect("Failed to spawn mpv event thread")
}
