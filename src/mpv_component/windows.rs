//! Windows `nsh-platform-windows` `NativeComponent` rendering `libmpv` frames via Direct2D.
//!
//! Draws directly onto NSH's Direct2D swap-chain (`NativeComponent::draw`) using
//! `MPV_RENDER_API_TYPE_SW` (`hwdec=auto-copy`), so all NSH OSD controls, popovers, and
//! dialogs composite cleanly over video without Win32 child-HWND airspace issues.

use std::{
    cell::RefCell,
    mem::ManuallyDrop,
    path::PathBuf,
    rc::Rc,
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
    },
};

use nsh_core::JsonValue;
use nsh_platform_windows::{
    ComponentContext, Components, NativeComponent,
    windows::Win32::{
        Graphics::{
            Direct2D::{
                Common::{D2D_RECT_F, D2D_SIZE_U, D2D1_ALPHA_MODE_IGNORE, D2D1_PIXEL_FORMAT},
                D2D1_BITMAP_OPTIONS_NONE, D2D1_BITMAP_PROPERTIES1, D2D1_INTERPOLATION_MODE_LINEAR,
                ID2D1DeviceContext,
            },
            Dxgi::Common::DXGI_FORMAT_B8G8R8A8_UNORM,
        },
        UI::WindowsAndMessaging::PostQuitMessage,
    },
};
use serde_json::json;

use super::{
    MPV_COMPONENT_NAME, THUMB_COMPONENT_NAME,
    core::{CommandOutcome, MpvCore, ThumbCore},
};
use crate::mpv_ffi::MpvSwRenderContext;

/// Registers `"cine/mpv"` and `"cine/thumb"` with an NSH Windows view's component registry.
pub fn register_mpv_component(
    components: &Components,
    initial_files: Vec<String>,
    _screenshot_path: Option<PathBuf>,
) {
    let initial = Arc::new(Mutex::new(Some(initial_files)));
    components.register(
        MPV_COMPONENT_NAME,
        Rc::new(move |ctx: ComponentContext| {
            let files = initial
                .lock()
                .ok()
                .and_then(|mut g| g.take())
                .unwrap_or_default();
            Box::new(WinMpvComponent::new(ctx, files))
        }),
    );
    components.register(
        THUMB_COMPONENT_NAME,
        Rc::new(move |ctx: ComponentContext| Box::new(WinThumbComponent::new(ctx))),
    );
}

fn draw_sw_frame(
    render_ctx: &MpvSwRenderContext,
    pixels: &RefCell<Vec<u8>>,
    dc: &ID2D1DeviceContext,
    size: (f32, f32),
) {
    if size.0 <= 1.0 || size.1 <= 1.0 {
        return;
    }
    let mut dpi_x = 96.0_f32;
    let mut dpi_y = 96.0_f32;
    // SAFETY: Direct2D call on the live context provided by NSH.
    unsafe { dc.GetDpi(&mut dpi_x, &mut dpi_y) };
    let scale_x = (dpi_x / 96.0).max(1.0);
    let scale_y = (dpi_y / 96.0).max(1.0);
    let w = ((size.0 * scale_x).round() as u32).clamp(2, 3840);
    let h = ((size.1 * scale_y).round() as u32).clamp(2, 2160);
    let stride = (w as usize) * 4;
    let byte_len = stride * (h as usize);

    let mut buf = pixels.borrow_mut();
    if buf.len() != byte_len {
        buf.resize(byte_len, 0);
    }

    if !render_ctx.render(w as i32, h as i32, stride, c"bgr0", &mut buf) {
        return;
    }

    let props = D2D1_BITMAP_PROPERTIES1 {
        pixelFormat: D2D1_PIXEL_FORMAT {
            format: DXGI_FORMAT_B8G8R8A8_UNORM,
            alphaMode: D2D1_ALPHA_MODE_IGNORE,
        },
        dpiX: 96.0,
        dpiY: 96.0,
        bitmapOptions: D2D1_BITMAP_OPTIONS_NONE,
        colorContext: ManuallyDrop::new(None),
    };
    let bmp_size = D2D_SIZE_U {
        width: w,
        height: h,
    };
    let dest = D2D_RECT_F {
        left: 0.0,
        top: 0.0,
        right: size.0,
        bottom: size.1,
    };

    // SAFETY: `buf` holds `h` rows of `stride` bytes (`bgr0`, opaque 32-bit pixels).
    unsafe {
        if let Ok(bitmap) = dc.CreateBitmap(bmp_size, Some(buf.as_ptr().cast()), stride as u32, &props) {
            dc.DrawBitmap(
                &bitmap,
                Some(&dest),
                1.0,
                D2D1_INTERPOLATION_MODE_LINEAR,
                None,
                None,
            );
        }
    }
}

struct WinMpvComponent {
    core: Option<MpvCore>,
    render_ctx: Option<MpvSwRenderContext>,
    pixels: RefCell<Vec<u8>>,
    redraw_pending: Arc<AtomicBool>,
}

impl WinMpvComponent {
    fn new(ctx: ComponentContext, initial_files: Vec<String>) -> Self {
        let emit_ctx = ctx.clone();
        let core = match MpvCore::new(Arc::new(move |name, data| emit_ctx.emit(name, data))) {
            Ok(c) => Some(c),
            Err(e) => {
                log::error!("Failed to initialize libmpv: {e}");
                ctx.emit("error", json!({ "message": format!("libmpv init failed: {e}") }));
                None
            }
        };
        let redraw_pending = Arc::new(AtomicBool::new(false));
        let rp = Arc::clone(&redraw_pending);
        let ctx_draw = ctx.clone();

        let render_ctx = core.as_ref().and_then(|c| {
            match MpvSwRenderContext::create(Arc::clone(&c.client), move || {
                if !rp.swap(true, Ordering::AcqRel) {
                    ctx_draw.redraw();
                }
            }) {
                Ok(rctx) => {
                    ctx.emit("ready", json!({ "ok": true }));
                    c.load_initial_or_session(&initial_files);
                    Some(rctx)
                }
                Err(e) => {
                    log::error!("Failed to create mpv software render context: {e}");
                    ctx.emit("error", json!({ "message": e }));
                    None
                }
            }
        });

        Self {
            core,
            render_ctx,
            pixels: RefCell::new(Vec::new()),
            redraw_pending,
        }
    }
}

impl NativeComponent for WinMpvComponent {
    fn draw(&self, dc: &ID2D1DeviceContext, size: (f32, f32)) {
        self.redraw_pending.store(false, Ordering::Release);
        if let Some(rctx) = self.render_ctx.as_ref() {
            draw_sw_frame(rctx, &self.pixels, dc, size);
        }
    }

    fn set_prop(&mut self, _name: &str, _value: Option<&JsonValue>) {}

    fn command(&mut self, name: &str, args: &JsonValue) {
        if let Some(core) = self.core.as_mut() {
            match core.handle_command(name, args) {
                CommandOutcome::Handled | CommandOutcome::SettingsApplied(_) => {}
                CommandOutcome::QuitRequested { force_watch_later } => {
                    core.write_watch_later_if_needed(force_watch_later);
                    // SAFETY: signals the Win32 message loop to exit cleanly.
                    unsafe { PostQuitMessage(0) };
                }
                CommandOutcome::Unhandled => {
                    log::debug!("Ignored platform command on Windows: {name}");
                }
            }
        } else if name == "quit_window" {
            // SAFETY: signals the Win32 message loop to exit cleanly.
            unsafe { PostQuitMessage(0) };
        }
    }
}

impl Drop for WinMpvComponent {
    fn drop(&mut self) {
        if let Some(core) = self.core.as_mut() {
            core.shutdown();
        }
        self.render_ctx.take();
    }
}

struct WinThumbComponent {
    core: Option<ThumbCore>,
    render_ctx: Option<MpvSwRenderContext>,
    pixels: RefCell<Vec<u8>>,
    redraw_pending: Arc<AtomicBool>,
}

impl WinThumbComponent {
    fn new(ctx: ComponentContext) -> Self {
        let core = ThumbCore::new().ok();
        let redraw_pending = Arc::new(AtomicBool::new(false));
        let rp = Arc::clone(&redraw_pending);

        let render_ctx = core.as_ref().and_then(|c| {
            MpvSwRenderContext::create(Arc::clone(&c.client), move || {
                if !rp.swap(true, Ordering::AcqRel) {
                    ctx.redraw();
                }
            })
            .ok()
        });

        Self {
            core,
            render_ctx,
            pixels: RefCell::new(Vec::new()),
            redraw_pending,
        }
    }
}

impl NativeComponent for WinThumbComponent {
    fn draw(&self, dc: &ID2D1DeviceContext, size: (f32, f32)) {
        self.redraw_pending.store(false, Ordering::Release);
        if let Some(rctx) = self.render_ctx.as_ref() {
            draw_sw_frame(rctx, &self.pixels, dc, size);
        }
    }

    fn set_prop(&mut self, name: &str, value: Option<&JsonValue>) {
        if let Some(core) = self.core.as_mut() {
            core.set_prop(name, value);
        }
    }

    fn command(&mut self, name: &str, args: &JsonValue) {
        if let Some(core) = self.core.as_mut() {
            core.command(name, args);
        }
    }
}

impl Drop for WinThumbComponent {
    fn drop(&mut self) {
        if let Some(core) = self.core.as_mut() {
            core.shutdown();
        }
        self.render_ctx.take();
    }
}
