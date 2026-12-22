//! macOS `nsh-platform-macos` `NativeComponent` rendering `libmpv` frames into a `CALayer`.
//!
//! Uses a pass-through `NSView` subclass (`hitTest:` returns `None`) so pointer clicks,
//! double-clicks, and drags reach NSH's UI overlay layers cleanly, while `libmpv` renders
//! frames via `MPV_RENDER_API_TYPE_SW` (`hwdec=auto-copy`) into `CGImage` layer contents.

use std::{
    cell::{Cell, RefCell},
    collections::HashMap,
    ffi::c_void,
    path::PathBuf,
    ptr::NonNull,
    rc::Rc,
    sync::{
        Arc, Mutex, OnceLock,
        atomic::{AtomicBool, AtomicU64, Ordering},
    },
};

use dispatch2::DispatchQueue;
use nsh_core::JsonValue;
use nsh_platform_macos::{
    ComponentContext, Components, NativeComponent,
    objc2::{
        DefinedClass, MainThreadMarker, MainThreadOnly, define_class, msg_send,
        rc::Retained,
        runtime::AnyObject,
    },
    objc2_app_kit::{NSResponder, NSView},
    objc2_foundation::{NSObject, NSObjectProtocol, NSPoint, NSRect},
    quit_app,
};
use objc2_core_foundation::CFRetained;
use objc2_core_graphics::{
    CGBitmapInfo, CGColorRenderingIntent, CGColorSpace, CGDataProvider, CGImage,
    CGImageAlphaInfo, CGImageByteOrderInfo, kCGColorSpaceSRGB,
};
use objc2_quartz_core::{CALayer, CATransaction, kCAGravityResize};
use serde_json::json;

use super::{
    MPV_COMPONENT_NAME, THUMB_COMPONENT_NAME,
    core::{CommandOutcome, MpvCore, ThumbCore},
};
use crate::mpv_ffi::{MpvClient, MpvSwRenderContext};

static NEXT_SURFACE_ID: AtomicU64 = AtomicU64::new(1);
static MAC_BUFFER_POOL: OnceLock<Mutex<Vec<Vec<u8>>>> = OnceLock::new();
const MAX_POOLED_BUFFERS: usize = 3;

fn buffer_pool() -> &'static Mutex<Vec<Vec<u8>>> {
    MAC_BUFFER_POOL.get_or_init(|| Mutex::new(Vec::with_capacity(MAX_POOLED_BUFFERS)))
}

fn take_pixel_buffer(byte_len: usize) -> Vec<u8> {
    if let Ok(mut pool) = buffer_pool().lock()
        && let Some(mut buf) = pool.pop()
    {
        if buf.len() != byte_len {
            buf.resize(byte_len, 0);
        }
        return buf;
    }
    vec![0u8; byte_len]
}

fn recycle_pixel_buffer(buf: Vec<u8>) {
    if let Ok(mut pool) = buffer_pool().lock()
        && pool.len() < MAX_POOLED_BUFFERS
    {
        pool.push(buf);
    }
}

struct MacSurface {
    view: Retained<NSView>,
    layer: Retained<CALayer>,
    render_ctx: MpvSwRenderContext,
}

thread_local! {
    static MAC_SURFACES: RefCell<HashMap<u64, MacSurface>> = RefCell::new(HashMap::new());
}

struct CineVideoIvars {
    surface_id: Cell<u64>,
}

define_class!(
    /// Layer-hosted video view that lets pointer events pass through to NSH's UI layers
    /// and re-renders when AppKit lays out a new size.
    #[unsafe(super(NSView, NSResponder, NSObject))]
    #[thread_kind = MainThreadOnly]
    #[ivars = CineVideoIvars]
    #[name = "CineMpvVideoView"]
    struct CineVideoView;

    unsafe impl NSObjectProtocol for CineVideoView {}

    impl CineVideoView {
        #[unsafe(method_id(hitTest:))]
        fn hit_test(&self, _point: NSPoint) -> Option<Retained<NSView>> {
            None
        }

        #[unsafe(method(layout))]
        fn layout(&self) {
            // SAFETY: NSView's standard layout pass on the main thread.
            let (): () = unsafe { msg_send![super(self), layout] };
            let id = self.ivars().surface_id.get();
            if id != 0 {
                render_surface(id);
            }
        }
    }
);

impl CineVideoView {
    fn new(mtm: MainThreadMarker, surface_id: u64) -> Retained<Self> {
        let this = mtm.alloc::<Self>().set_ivars(CineVideoIvars {
            surface_id: Cell::new(surface_id),
        });
        // SAFETY: NSView's designated initializer on the main thread.
        unsafe { msg_send![super(this), initWithFrame: NSRect::ZERO] }
    }
}

/// Registers `"cine/mpv"` and `"cine/thumb"` with an NSH macOS view's component registry.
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
            Box::new(MacMpvComponent::new(ctx, files))
        }),
    );
    components.register(
        THUMB_COMPONENT_NAME,
        Rc::new(move |ctx: ComponentContext| Box::new(MacThumbComponent::new(ctx))),
    );
}

fn make_cg_image(width: usize, height: usize, pixels: Vec<u8>) -> Option<CFRetained<CGImage>> {
    unsafe extern "C-unwind" fn release(info: *mut c_void, _: NonNull<c_void>, _: usize) {
        // SAFETY: `info` is the Box<Vec<u8>> transferred to CGDataProvider below.
        let buf = unsafe { *Box::from_raw(info.cast::<Vec<u8>>()) };
        recycle_pixel_buffer(buf);
    }

    // SAFETY: CoreGraphics constant.
    let space = CGColorSpace::with_name(Some(unsafe { kCGColorSpaceSRGB }))?;
    let stride = width * 4;
    let byte_len = pixels.len();
    let owner = Box::into_raw(Box::new(pixels));
    // SAFETY: `owner` is valid and non-null; the Vec's heap buffer lives until `release`.
    let ptr = unsafe { (*owner).as_ptr() };

    // SAFETY: `owner` keeps the backing Vec alive until CoreGraphics invokes `release`.
    let provider = unsafe { CGDataProvider::with_data(owner.cast(), ptr.cast(), byte_len, Some(release)) };
    let Some(provider) = provider else {
        // SAFETY: provider creation failed so ownership was not transferred.
        drop(unsafe { Box::from_raw(owner) });
        return None;
    };

    // SAFETY: dimensions and stride match `rgb0` (4 bytes/pixel, opaque alpha ignored).
    unsafe {
        CGImage::new(
            width,
            height,
            8,
            32,
            stride,
            Some(&space),
            CGBitmapInfo(CGImageAlphaInfo::NoneSkipLast.0 | CGImageByteOrderInfo::Order32Big.0),
            Some(&provider),
            std::ptr::null(),
            true,
            CGColorRenderingIntent::RenderingIntentDefault,
        )
    }
}

fn cg_image_as_object(image: &CGImage) -> Retained<AnyObject> {
    let ptr = image as *const CGImage as *mut AnyObject;
    // SAFETY: CoreFoundation CGImage objects are toll-free bridged to Objective-C objects.
    unsafe { Retained::retain(ptr) }.expect("CGImage retain")
}

fn render_surface(surface_id: u64) {
    MAC_SURFACES.with(|map| {
        let map = map.borrow();
        let Some(surf) = map.get(&surface_id) else {
            return;
        };
        let bounds = surf.view.bounds();
        if bounds.size.width <= 1.0 || bounds.size.height <= 1.0 {
            return;
        }
        let scale = surf
            .view
            .window()
            .map(|w| w.backingScaleFactor())
            .unwrap_or(2.0)
            .max(1.0);
        let w = ((bounds.size.width * scale).round() as usize).clamp(2, 3840);
        let h = ((bounds.size.height * scale).round() as usize).clamp(2, 2160);
        let stride = w * 4;
        let mut pixels = take_pixel_buffer(stride * h);

        if !surf
            .render_ctx
            .render(w as i32, h as i32, stride, c"rgb0", &mut pixels)
        {
            recycle_pixel_buffer(pixels);
            return;
        }

        if let Some(img) = make_cg_image(w, h, pixels) {
            let obj = cg_image_as_object(&img);
            CATransaction::begin();
            CATransaction::setDisableActions(true);
            // SAFETY: a CGImage is a valid CALayer `contents` object.
            unsafe { surf.layer.setContents(Some(&obj)) };
            CATransaction::commit();
        }
    });
}

fn create_mac_surface(
    client: Arc<MpvClient>,
) -> Result<(u64, Retained<NSView>), String> {
    let mtm = MainThreadMarker::new().expect("macOS NativeComponent must be created on main thread");
    let surface_id = NEXT_SURFACE_ID.fetch_add(1, Ordering::Relaxed);

    let layer = CALayer::new();
    // SAFETY: Core Animation constant.
    layer.setContentsGravity(unsafe { kCAGravityResize });

    let view_sub = CineVideoView::new(mtm, surface_id);
    view_sub.setLayer(Some(&layer));
    view_sub.setWantsLayer(true);
    let view: Retained<NSView> = Retained::into_super(view_sub);

    let render_queued = Arc::new(AtomicBool::new(false));
    let rq = Arc::clone(&render_queued);
    let render_ctx = MpvSwRenderContext::create(client, move || {
        if rq.swap(true, Ordering::AcqRel) {
            return;
        }
        let rq_inner = Arc::clone(&rq);
        DispatchQueue::main().exec_async(move || {
            rq_inner.store(false, Ordering::Release);
            render_surface(surface_id);
        });
    })?;

    let view_ret = view.clone();
    MAC_SURFACES.with(|map| {
        map.borrow_mut().insert(
            surface_id,
            MacSurface {
                view,
                layer,
                render_ctx,
            },
        );
    });

    Ok((surface_id, view_ret))
}

struct MacMpvComponent {
    view: Retained<NSView>,
    surface_id: Option<u64>,
    core: Option<MpvCore>,
}

impl MacMpvComponent {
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

        if let Some(c) = core.as_ref() {
            match create_mac_surface(Arc::clone(&c.client)) {
                Ok((surface_id, view)) => {
                    ctx.emit("ready", json!({ "ok": true }));
                    c.load_initial_or_session(&initial_files);
                    return Self {
                        view,
                        surface_id: Some(surface_id),
                        core,
                    };
                }
                Err(e) => {
                    log::error!("Failed to create macOS mpv render surface: {e}");
                    ctx.emit("error", json!({ "message": e }));
                }
            }
        }

        let mtm =
            MainThreadMarker::new().expect("macOS NativeComponent must be created on main thread");
        let fallback = Retained::into_super(CineVideoView::new(mtm, 0));
        Self {
            view: fallback,
            surface_id: None,
            core,
        }
    }
}

impl NativeComponent for MacMpvComponent {
    fn view(&self) -> Retained<NSView> {
        self.view.clone()
    }

    fn set_prop(&mut self, _name: &str, _value: Option<&JsonValue>) {}

    fn command(&mut self, name: &str, args: &JsonValue) {
        if let Some(core) = self.core.as_mut() {
            match core.handle_command(name, args) {
                CommandOutcome::Handled | CommandOutcome::SettingsApplied(_) => {}
                CommandOutcome::QuitRequested { force_watch_later } => {
                    core.write_watch_later_if_needed(force_watch_later);
                    quit_app();
                }
                CommandOutcome::Unhandled => {
                    log::debug!("Ignored platform command on macOS: {name}");
                }
            }
        } else if name == "quit_window" {
            quit_app();
        }
    }
}

impl Drop for MacMpvComponent {
    fn drop(&mut self) {
        if let Some(core) = self.core.as_mut() {
            core.shutdown();
        }
        if let Some(id) = self.surface_id.take() {
            MAC_SURFACES.with(|map| {
                map.borrow_mut().remove(&id);
            });
        }
    }
}

struct MacThumbComponent {
    view: Retained<NSView>,
    surface_id: Option<u64>,
    core: Option<ThumbCore>,
}

impl MacThumbComponent {
    fn new(_ctx: ComponentContext) -> Self {
        let core = ThumbCore::new().ok();
        if let Some(c) = core.as_ref()
            && let Ok((surface_id, view)) = create_mac_surface(Arc::clone(&c.client))
        {
            return Self {
                view,
                surface_id: Some(surface_id),
                core,
            };
        }
        let mtm =
            MainThreadMarker::new().expect("macOS NativeComponent must be created on main thread");
        let fallback = Retained::into_super(CineVideoView::new(mtm, 0));
        Self {
            view: fallback,
            surface_id: None,
            core,
        }
    }
}

impl NativeComponent for MacThumbComponent {
    fn view(&self) -> Retained<NSView> {
        self.view.clone()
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

impl Drop for MacThumbComponent {
    fn drop(&mut self) {
        if let Some(core) = self.core.as_mut() {
            core.shutdown();
        }
        if let Some(id) = self.surface_id.take() {
            MAC_SURFACES.with(|map| {
                map.borrow_mut().remove(&id);
            });
        }
    }
}
