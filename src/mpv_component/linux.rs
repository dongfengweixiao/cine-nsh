//! Linux `nsh-platform-linux` `NativeComponent` hosting `gtk4::GLArea` + `libmpv` OpenGL renderer.

use std::{
    cell::RefCell,
    collections::HashMap,
    path::PathBuf,
    rc::Rc,
    sync::{
        Arc,
        atomic::{AtomicBool, AtomicU64, Ordering},
    },
};

use gtk4::{self as gtk, glib, prelude::*};
use nsh_core::JsonValue;
use nsh_platform_linux::{ComponentContext, Components, NativeComponent};
use serde_json::json;

use super::{
    MPV_COMPONENT_NAME, THUMB_COMPONENT_NAME,
    chrome::{
        ChromeSyncState, OverlayMenuSlot, apply_menu_button_state, collect_window_controls,
        ensure_overlay_menu_button, fullscreen_decoration_layout, install_window_controls_css,
        strip_icon_and_menu_from_layout,
    },
    core::{CommandOutcome, MpvCore},
    events::resolve_font_name_via_fc_match,
    screenshot::schedule_screenshot_capture,
    thumbnail::ThumbPreviewComponent,
};
use crate::{
    i18n::tr_sys,
    mpv_ffi::{MpvClient, MpvRenderContext, resolve_gdk_display_handle},
};

static NEXT_AREA_ID: AtomicU64 = AtomicU64::new(1);

thread_local! {
    static GL_AREAS: RefCell<HashMap<u64, glib::WeakRef<gtk::GLArea>>> =
        RefCell::new(HashMap::new());
}

/// Shared realize helper that binds a `gtk::GLArea` to a `libmpv` OpenGL render context
/// and schedules throttled `queue_render()` wakes on GTK's main loop.
pub(super) fn attach_mpv_render_context(
    area: &gtk::GLArea,
    client: Arc<MpvClient>,
) -> Result<MpvRenderContext, String> {
    area.make_current();
    if let Some(err) = area.error() {
        return Err(err.to_string());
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

    MpvRenderContext::create(client, display_handle, move || {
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
    })
}

/// Registers `"cine/mpv"` (main video) and `"cine/thumb"` (seek-bar thumbnail preview)
/// native components with an NSH Linux view's component registry.
pub fn register_mpv_component(
    components: &Components,
    initial_files: Vec<String>,
    screenshot_path: Option<PathBuf>,
) {
    let initial = Arc::new(std::sync::Mutex::new(Some((
        initial_files,
        screenshot_path,
    ))));
    components.register(
        MPV_COMPONENT_NAME,
        Rc::new(move |ctx: ComponentContext| {
            let (files, shot_path) = initial
                .lock()
                .ok()
                .and_then(|mut g| g.take())
                .unwrap_or_default();
            Box::new(MpvVideoComponent::new(ctx, files, shot_path))
        }),
    );
    components.register(
        THUMB_COMPONENT_NAME,
        Rc::new(move |ctx: ComponentContext| Box::new(ThumbPreviewComponent::new(ctx))),
    );
}

pub struct MpvVideoComponent {
    offload: gtk::GraphicsOffload,
    gl_area: gtk::GLArea,
    render_ctx: Rc<RefCell<Option<MpvRenderContext>>>,
    core: Option<MpvCore>,
    ctx: ComponentContext,
    base_decoration_layout: String,
    cursor_hidden: bool,
    menu_button: OverlayMenuSlot,
    chrome_state: Rc<RefCell<ChromeSyncState>>,
}

impl MpvVideoComponent {
    fn new(
        ctx: ComponentContext,
        initial_files: Vec<String>,
        screenshot_path: Option<PathBuf>,
    ) -> Self {
        install_window_controls_css();

        let emit_ctx = ctx.clone();
        let core = match MpvCore::new(Arc::new(move |name, data| emit_ctx.emit(name, data))) {
            Ok(c) => Some(c),
            Err(e) => {
                log::error!("Failed to initialize libmpv: {e}");
                ctx.emit("error", json!({ "message": format!("libmpv init failed: {e}") }));
                None
            }
        };

        let gl_area = gtk::GLArea::new();
        gl_area.set_hexpand(true);
        gl_area.set_vexpand(true);
        gl_area.set_auto_render(false);
        gl_area.set_can_target(false);

        let offload = gtk::GraphicsOffload::new(Some(&gl_area));
        offload.set_can_target(false);
        offload.set_enabled(
            if core.as_ref().is_some_and(|c| c.initial_settings.graphics_offload) {
                gtk::GraphicsOffloadEnabled::Enabled
            } else {
                gtk::GraphicsOffloadEnabled::Disabled
            },
        );

        let render_ctx: Rc<RefCell<Option<MpvRenderContext>>> = Rc::new(RefCell::new(None));
        let menu_button: OverlayMenuSlot = Rc::new(RefCell::new(None));
        let chrome_state = Rc::new(RefCell::new(ChromeSyncState::default()));

        // Realize: attach libmpv OpenGL render context and mount the overlay Main Menu button.
        {
            let client_ref = core.as_ref().map(|c| Arc::clone(&c.client));
            let render_ctx_ref = Rc::clone(&render_ctx);
            let ctx_ready = ctx.clone();
            let menu_slot_realize = Rc::clone(&menu_button);
            let chrome_state_realize = Rc::clone(&chrome_state);
            let initial_files_clone = initial_files.clone();
            let screenshot_clone = screenshot_path.clone();
            let restore_session = core
                .as_ref()
                .is_some_and(|c| c.initial_settings.save_session)
                && initial_files.is_empty();
            let session_path = core.as_ref().map(|c| c.paths.last_playlist_file.clone());

            gl_area.connect_realize(move |area| {
                {
                    let weak_area = area.downgrade();
                    let slot = Rc::clone(&menu_slot_realize);
                    let cstate = Rc::clone(&chrome_state_realize);
                    let ctx_menu = ctx_ready.clone();
                    glib::idle_add_local_once(move || {
                        if let Some(a) = weak_area.upgrade()
                            && let Some(win) = a.root().and_then(|r| r.downcast::<gtk::Window>().ok())
                        {
                            ensure_overlay_menu_button(&win, &slot, &cstate, &ctx_menu);
                        }
                    });
                }
                if let Some(shot_path) = screenshot_clone.clone() {
                    schedule_screenshot_capture(area, shot_path, !initial_files_clone.is_empty());
                }
                let Some(client_ref) = client_ref.as_ref().map(Arc::clone) else {
                    return;
                };
                match attach_mpv_render_context(area, Arc::clone(&client_ref)) {
                    Ok(rctx) => {
                        *render_ctx_ref.borrow_mut() = Some(rctx);
                        ctx_ready.emit("ready", json!({ "ok": true }));

                        if !initial_files_clone.is_empty() {
                            for (idx, file) in initial_files_clone.iter().enumerate() {
                                let mode = if idx == 0 { "replace" } else { "append-play" };
                                let _ = client_ref.command_async(&["loadfile", file, mode]);
                            }
                        } else if restore_session
                            && let Some(session_path) = session_path.as_ref()
                            && session_path.exists()
                            && std::fs::metadata(session_path).is_ok_and(|m| m.len() > 0)
                        {
                            let p = session_path.to_string_lossy().into_owned();
                            let _ = client_ref.command_async(&["loadfile", &p, "replace"]);
                            ctx_ready
                                .emit("toast", json!({ "message": tr_sys("Session Restored") }));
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

        let base_decoration_layout = gtk::Settings::default()
            .and_then(|s| s.gtk_decoration_layout())
            .map(|l| strip_icon_and_menu_from_layout(&l))
            .filter(|l| !l.trim().is_empty())
            .unwrap_or_else(|| ":minimize,maximize,close".to_owned());

        Self {
            offload,
            gl_area,
            render_ctx,
            core,
            ctx,
            base_decoration_layout,
            cursor_hidden: false,
            menu_button,
            chrome_state,
        }
    }

    fn root_window(&self) -> Option<gtk::Window> {
        self.offload
            .root()
            .and_then(|r| r.downcast::<gtk::Window>().ok())
    }

    fn set_chrome_visible(&self, state: ChromeSyncState) {
        *self.chrome_state.borrow_mut() = state.clone();
        let Some(win) = self.root_window() else {
            return;
        };
        ensure_overlay_menu_button(&win, &self.menu_button, &self.chrome_state, &self.ctx);
        let mut controls = Vec::new();
        collect_window_controls(win.upcast_ref::<gtk::Widget>(), &mut controls);
        let target_layout = if state.fullscreen {
            fullscreen_decoration_layout(&self.base_decoration_layout)
        } else {
            self.base_decoration_layout.as_str()
        };
        let mut layout_changed = false;
        for wc in controls {
            if wc.decoration_layout().as_deref() != Some(target_layout) {
                wc.set_decoration_layout(Some(target_layout));
                layout_changed = true;
            }
            if state.visible {
                wc.remove_css_class("cine-chrome-hidden");
                wc.set_opacity(1.0);
                wc.set_can_target(true);
                wc.set_sensitive(true);
                wc.set_visible(!wc.is_empty());
            } else {
                wc.add_css_class("cine-chrome-hidden");
                wc.set_opacity(0.0);
                wc.set_can_target(false);
                wc.set_sensitive(false);
                wc.set_visible(false);
            }
        }
        if let Some((ov_weak, btn)) = self.menu_button.borrow().as_ref() {
            apply_menu_button_state(btn, &state);
            if let Some(ov) = ov_weak.upgrade() {
                ov.queue_allocate();
                if layout_changed {
                    let ov_idle = ov.downgrade();
                    glib::idle_add_local_once(move || {
                        if let Some(ov) = ov_idle.upgrade() {
                            ov.queue_allocate();
                        }
                    });
                }
            }
        }
    }

    fn quit_gracefully(&self, force_watch_later: bool) {
        if let Some(core) = self.core.as_ref() {
            core.write_watch_later_if_needed(force_watch_later);
        }
        if let Some(win) = self.root_window() {
            if let Some(app) = win.application() {
                app.quit();
            } else {
                win.close();
            }
        }
    }

    fn open_font_picker(&self, title: String) {
        let Some(win) = self.root_window() else {
            return;
        };
        let dialog = gtk::FontDialog::builder().title(&title).modal(true).build();
        let ctx = self.ctx.clone();
        dialog.choose_face(
            Some(&win),
            None::<&gtk::pango::FontFace>,
            gtk::gio::Cancellable::NONE,
            move |res| {
                if let Ok(face) = res {
                    let family = face.family().name().to_string();
                    let style = face.face_name().to_string();
                    let resolved = resolve_font_name_via_fc_match(&family, &style)
                        .unwrap_or_else(|| format!("{family} {style}").trim().to_owned());
                    ctx.emit("font_picked", json!({ "font": resolved }));
                }
            },
        );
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
        if let Some(core) = self.core.as_mut() {
            match core.handle_command(name, args) {
                CommandOutcome::Handled => return,
                CommandOutcome::SettingsApplied(s) => {
                    self.offload.set_enabled(if s.graphics_offload {
                        gtk::GraphicsOffloadEnabled::Enabled
                    } else {
                        gtk::GraphicsOffloadEnabled::Disabled
                    });
                    return;
                }
                CommandOutcome::QuitRequested { force_watch_later } => {
                    self.quit_gracefully(force_watch_later);
                    return;
                }
                CommandOutcome::Unhandled => {}
            }
        } else if name == "quit_window" {
            self.quit_gracefully(false);
            return;
        }

        match name {
            "set_cursor_hidden" => {
                let hidden = args.get("hidden").and_then(|v| v.as_bool()).unwrap_or(false);
                if self.cursor_hidden != hidden {
                    self.cursor_hidden = hidden;
                    if let Some(win) = self.root_window() {
                        win.set_cursor_from_name(if hidden { Some("none") } else { None });
                    }
                }
            }
            "set_chrome_visible" => {
                let visible = args
                    .get("visible")
                    .and_then(|v| v.as_bool())
                    .unwrap_or(true);
                let fullscreen = args
                    .get("fullscreen")
                    .and_then(|v| v.as_bool())
                    .unwrap_or(false);
                let menu_open = args
                    .get("menu_open")
                    .and_then(|v| v.as_bool())
                    .unwrap_or(false);
                let menu_dimmed = args
                    .get("menu_dimmed")
                    .and_then(|v| v.as_bool())
                    .unwrap_or(false);
                let menu_tooltip = args
                    .get("menu_tooltip")
                    .and_then(|v| v.as_str())
                    .map(ToOwned::to_owned)
                    .unwrap_or_else(|| tr_sys("Main Menu"));
                self.set_chrome_visible(ChromeSyncState {
                    visible,
                    fullscreen,
                    menu_open,
                    menu_dimmed,
                    menu_tooltip,
                });
            }
            "pick_font" => {
                let title = args
                    .get("title")
                    .and_then(|v| v.as_str())
                    .unwrap_or("Subtitle Font")
                    .to_owned();
                self.open_font_picker(title);
            }
            _ => {
                log::debug!("Unknown mpv command: {name}");
            }
        }
    }
}

impl Drop for MpvVideoComponent {
    fn drop(&mut self) {
        if let Some((ov_weak, btn)) = self.menu_button.borrow_mut().take()
            && let Some(ov) = ov_weak.upgrade()
        {
            ov.remove_overlay(&btn);
        }
        if let Some(core) = self.core.as_mut() {
            core.shutdown();
        }
        if self.gl_area.is_realized() {
            self.gl_area.make_current();
        }
        self.render_ctx.borrow_mut().take();
    }
}
