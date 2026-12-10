//! Safe Rust FFI bindings for `libmpv` 2.x client, OpenGL, and software render context APIs.
//!
//! ABI matches `mpv/client.h`, `mpv/render.h`, and `mpv/render_gl.h`.

#![allow(non_camel_case_types, dead_code)]

use std::{
    ffi::{CStr, CString, c_char, c_double, c_int, c_void},
    ptr,
    sync::Arc,
};

use serde_json::{Map, Value as JsonValue};

// --- libmpv C types & constants -----------------------------------------------------------

#[repr(C)]
pub struct mpv_handle {
    _private: [u8; 0],
}

#[repr(C)]
pub struct mpv_render_context {
    _private: [u8; 0],
}

pub const MPV_FORMAT_NONE: c_int = 0;
pub const MPV_FORMAT_STRING: c_int = 1;
pub const MPV_FORMAT_OSD_STRING: c_int = 2;
pub const MPV_FORMAT_FLAG: c_int = 3;
pub const MPV_FORMAT_INT64: c_int = 4;
pub const MPV_FORMAT_DOUBLE: c_int = 5;
pub const MPV_FORMAT_NODE: c_int = 6;
pub const MPV_FORMAT_NODE_ARRAY: c_int = 7;
pub const MPV_FORMAT_NODE_MAP: c_int = 8;
pub const MPV_FORMAT_BYTE_ARRAY: c_int = 9;

pub const MPV_EVENT_NONE: c_int = 0;
pub const MPV_EVENT_SHUTDOWN: c_int = 1;
pub const MPV_EVENT_LOG_MESSAGE: c_int = 2;
pub const MPV_EVENT_START_FILE: c_int = 6;
pub const MPV_EVENT_END_FILE: c_int = 7;
pub const MPV_EVENT_FILE_LOADED: c_int = 8;
pub const MPV_EVENT_IDLE: c_int = 11;
pub const MPV_EVENT_VIDEO_RECONFIG: c_int = 17;
pub const MPV_EVENT_SEEK: c_int = 20;
pub const MPV_EVENT_PLAYBACK_RESTART: c_int = 21;
pub const MPV_EVENT_PROPERTY_CHANGE: c_int = 22;

pub const MPV_RENDER_PARAM_INVALID: c_int = 0;
pub const MPV_RENDER_PARAM_API_TYPE: c_int = 1;
pub const MPV_RENDER_PARAM_OPENGL_INIT_PARAMS: c_int = 2;
pub const MPV_RENDER_PARAM_OPENGL_FBO: c_int = 3;
pub const MPV_RENDER_PARAM_FLIP_Y: c_int = 4;
pub const MPV_RENDER_PARAM_X11_DISPLAY: c_int = 8;
pub const MPV_RENDER_PARAM_WL_DISPLAY: c_int = 9;
pub const MPV_RENDER_PARAM_BLOCK_FOR_TARGET_TIME: c_int = 12;
pub const MPV_RENDER_PARAM_SW_SIZE: c_int = 17;
pub const MPV_RENDER_PARAM_SW_FORMAT: c_int = 18;
pub const MPV_RENDER_PARAM_SW_STRIDE: c_int = 19;
pub const MPV_RENDER_PARAM_SW_POINTER: c_int = 20;

#[cfg(target_os = "linux")]
pub const GL_FRAMEBUFFER_BINDING: std::ffi::c_uint = 0x8CA6;

#[repr(C)]
pub union mpv_node_union {
    pub string: *mut c_char,
    pub flag: c_int,
    pub int64: i64,
    pub double_: c_double,
    pub list: *mut mpv_node_list,
    pub ba: *mut c_void,
}

#[repr(C)]
pub struct mpv_node {
    pub u: mpv_node_union,
    pub format: c_int,
}

#[repr(C)]
pub struct mpv_node_list {
    pub num: c_int,
    pub values: *mut mpv_node,
    pub keys: *mut *mut c_char,
}

#[repr(C)]
pub struct mpv_event {
    pub event_id: c_int,
    pub error: c_int,
    pub reply_userdata: u64,
    pub data: *mut c_void,
}

#[repr(C)]
pub struct mpv_event_property {
    pub name: *const c_char,
    pub format: c_int,
    pub data: *mut c_void,
}

#[repr(C)]
pub struct mpv_event_end_file {
    pub reason: c_int,
    pub error: c_int,
    pub playlist_entry_id: i64,
    pub playlist_insert_id: i64,
    pub playlist_insert_num_entries: c_int,
}

#[repr(C)]
pub struct mpv_render_param {
    pub type_: c_int,
    pub data: *mut c_void,
}

pub type GetProcAddressFn = unsafe extern "C" fn(ctx: *mut c_void, name: *const c_char) -> *mut c_void;
pub type RenderUpdateFn = unsafe extern "C" fn(cb_ctx: *mut c_void);

#[repr(C)]
pub struct mpv_opengl_init_params {
    pub get_proc_address: Option<GetProcAddressFn>,
    pub get_proc_address_ctx: *mut c_void,
}

#[repr(C)]
pub struct mpv_opengl_fbo {
    pub fbo: c_int,
    pub w: c_int,
    pub h: c_int,
    pub internal_format: c_int,
}

unsafe extern "C" {
    fn mpv_create() -> *mut mpv_handle;
    fn mpv_initialize(ctx: *mut mpv_handle) -> c_int;
    fn mpv_terminate_destroy(ctx: *mut mpv_handle);
    fn mpv_error_string(error: c_int) -> *const c_char;
    fn mpv_free(data: *mut c_void);
    fn mpv_free_node_contents(node: *mut mpv_node);
    fn mpv_set_option_string(
        ctx: *mut mpv_handle,
        name: *const c_char,
        data: *const c_char,
    ) -> c_int;
    fn mpv_command(ctx: *mut mpv_handle, args: *const *const c_char) -> c_int;
    fn mpv_command_async(
        ctx: *mut mpv_handle,
        reply_userdata: u64,
        args: *const *const c_char,
    ) -> c_int;
    fn mpv_set_property_string(
        ctx: *mut mpv_handle,
        name: *const c_char,
        data: *const c_char,
    ) -> c_int;
    fn mpv_set_property_async(
        ctx: *mut mpv_handle,
        reply_userdata: u64,
        name: *const c_char,
        format: c_int,
        data: *mut c_void,
    ) -> c_int;
    fn mpv_get_property(
        ctx: *mut mpv_handle,
        name: *const c_char,
        format: c_int,
        data: *mut c_void,
    ) -> c_int;
    fn mpv_get_property_string(ctx: *mut mpv_handle, name: *const c_char) -> *mut c_char;
    fn mpv_observe_property(
        ctx: *mut mpv_handle,
        reply_userdata: u64,
        name: *const c_char,
        format: c_int,
    ) -> c_int;
    fn mpv_wait_event(ctx: *mut mpv_handle, timeout: c_double) -> *mut mpv_event;
    fn mpv_wakeup(ctx: *mut mpv_handle);

    fn mpv_render_context_create(
        res: *mut *mut mpv_render_context,
        mpv: *mut mpv_handle,
        params: *mut mpv_render_param,
    ) -> c_int;
    fn mpv_render_context_set_update_callback(
        ctx: *mut mpv_render_context,
        callback: Option<RenderUpdateFn>,
        callback_ctx: *mut c_void,
    );
    fn mpv_render_context_render(
        ctx: *mut mpv_render_context,
        params: *mut mpv_render_param,
    ) -> c_int;
    fn mpv_render_context_free(ctx: *mut mpv_render_context);
}

#[cfg(target_os = "linux")]
unsafe extern "C" {
    fn eglGetProcAddress(procname: *const c_char) -> *mut c_void;
    fn glGetIntegerv(pname: std::ffi::c_uint, data: *mut c_int);
}

// --- Safe Rust Wrapper --------------------------------------------------------------------

/// Thread-safe handle to an initialized `mpv_handle`.
///
/// `libmpv` API calls on a `mpv_handle` are documented as thread-safe (except
/// `mpv_terminate_destroy`, which runs once when the final `Arc` drops).
pub struct MpvClient {
    handle: *mut mpv_handle,
}

unsafe impl Send for MpvClient {}
unsafe impl Sync for MpvClient {}

impl MpvClient {
    pub fn create_uninitialized() -> Result<Self, String> {
        unsafe {
            // libmpv requires LC_NUMERIC=C on Unix before mpv_create / mpv_initialize.
            #[cfg(unix)]
            {
                let c_locale = CString::new("C").unwrap();
                libc::setlocale(libc::LC_NUMERIC, c_locale.as_ptr());
            }

            let handle = mpv_create();
            if handle.is_null() {
                return Err("mpv_create() returned null".to_owned());
            }
            Ok(Self { handle })
        }
    }

    pub fn set_option_string(&self, name: &str, value: &str) -> Result<(), String> {
        let cname = CString::new(name).map_err(|e| e.to_string())?;
        let cval = CString::new(value).map_err(|e| e.to_string())?;
        let err = unsafe { mpv_set_option_string(self.handle, cname.as_ptr(), cval.as_ptr()) };
        check_err(err)
    }

    pub fn initialize(&self) -> Result<(), String> {
        let err = unsafe { mpv_initialize(self.handle) };
        check_err(err)
    }

    pub fn raw(&self) -> *mut mpv_handle {
        self.handle
    }

    pub fn command(&self, args: &[&str]) -> Result<(), String> {
        let cstrings: Vec<CString> = args
            .iter()
            .map(|a| CString::new(*a).unwrap_or_else(|_| CString::new("").unwrap()))
            .collect();
        let mut ptrs: Vec<*const c_char> = cstrings.iter().map(|s| s.as_ptr()).collect();
        ptrs.push(ptr::null());
        let err = unsafe { mpv_command(self.handle, ptrs.as_ptr()) };
        check_err(err)
    }

    pub fn command_async(&self, args: &[&str]) -> Result<(), String> {
        let cstrings: Vec<CString> = args
            .iter()
            .map(|a| CString::new(*a).unwrap_or_else(|_| CString::new("").unwrap()))
            .collect();
        let mut ptrs: Vec<*const c_char> = cstrings.iter().map(|s| s.as_ptr()).collect();
        ptrs.push(ptr::null());
        let err = unsafe { mpv_command_async(self.handle, 0, ptrs.as_ptr()) };
        check_err(err)
    }

    pub fn set_property_string(&self, name: &str, value: &str) -> Result<(), String> {
        let cname = CString::new(name).map_err(|e| e.to_string())?;
        let cval = CString::new(value).map_err(|e| e.to_string())?;
        let err = unsafe { mpv_set_property_string(self.handle, cname.as_ptr(), cval.as_ptr()) };
        check_err(err)
    }

    pub fn set_property_flag(&self, name: &str, value: bool) -> Result<(), String> {
        let cname = CString::new(name).map_err(|e| e.to_string())?;
        let mut flag: c_int = if value { 1 } else { 0 };
        let err = unsafe {
            mpv_set_property_async(
                self.handle,
                0,
                cname.as_ptr(),
                MPV_FORMAT_FLAG,
                (&mut flag as *mut c_int).cast(),
            )
        };
        check_err(err)
    }

    pub fn set_property_double(&self, name: &str, value: f64) -> Result<(), String> {
        let cname = CString::new(name).map_err(|e| e.to_string())?;
        let mut val: c_double = value;
        let err = unsafe {
            mpv_set_property_async(
                self.handle,
                0,
                cname.as_ptr(),
                MPV_FORMAT_DOUBLE,
                (&mut val as *mut c_double).cast(),
            )
        };
        check_err(err)
    }

    pub fn set_property_i64(&self, name: &str, value: i64) -> Result<(), String> {
        let cname = CString::new(name).map_err(|e| e.to_string())?;
        let mut val: i64 = value;
        let err = unsafe {
            mpv_set_property_async(
                self.handle,
                0,
                cname.as_ptr(),
                MPV_FORMAT_INT64,
                (&mut val as *mut i64).cast(),
            )
        };
        check_err(err)
    }

    pub fn get_property_i64(&self, name: &str) -> Option<i64> {
        let cname = CString::new(name).ok()?;
        let mut val: i64 = 0;
        let err = unsafe {
            mpv_get_property(
                self.handle,
                cname.as_ptr(),
                MPV_FORMAT_INT64,
                (&mut val as *mut i64).cast(),
            )
        };
        if err < 0 { None } else { Some(val) }
    }

    pub fn get_property_double(&self, name: &str) -> Option<f64> {
        let cname = CString::new(name).ok()?;
        let mut val: f64 = 0.0;
        let err = unsafe {
            mpv_get_property(
                self.handle,
                cname.as_ptr(),
                MPV_FORMAT_DOUBLE,
                (&mut val as *mut f64).cast(),
            )
        };
        if err < 0 { None } else { Some(val) }
    }

    pub fn get_property_string(&self, name: &str) -> Option<String> {
        let cname = CString::new(name).ok()?;
        unsafe {
            let ptr = mpv_get_property_string(self.handle, cname.as_ptr());
            if ptr.is_null() {
                return None;
            }
            let s = CStr::from_ptr(ptr).to_string_lossy().into_owned();
            mpv_free(ptr.cast());
            Some(s)
        }
    }

    pub fn get_property_json(&self, name: &str) -> Option<JsonValue> {
        let cname = CString::new(name).ok()?;
        unsafe {
            let mut node = mpv_node {
                u: mpv_node_union { int64: 0 },
                format: MPV_FORMAT_NONE,
            };
            let err = mpv_get_property(
                self.handle,
                cname.as_ptr(),
                MPV_FORMAT_NODE,
                (&mut node as *mut mpv_node).cast(),
            );
            if err < 0 {
                return None;
            }
            let json = mpv_node_to_json(&node);
            mpv_free_node_contents(&mut node);
            Some(json)
        }
    }

    pub fn observe_property(&self, name: &str, format: c_int) -> Result<(), String> {
        let cname = CString::new(name).map_err(|e| e.to_string())?;
        let err = unsafe { mpv_observe_property(self.handle, 0, cname.as_ptr(), format) };
        check_err(err)
    }

    pub fn wakeup(&self) {
        unsafe {
            mpv_wakeup(self.handle);
        }
    }

    /// Blocks until the next mpv event or timeout (in seconds; negative waits indefinitely).
    pub fn wait_event(&self, timeout_secs: f64) -> MpvEvent {
        unsafe {
            let ev = mpv_wait_event(self.handle, timeout_secs);
            if ev.is_null() {
                return MpvEvent::None;
            }
            let ev = &*ev;
            match ev.event_id {
                MPV_EVENT_NONE => MpvEvent::None,
                MPV_EVENT_SHUTDOWN => MpvEvent::Shutdown,
                MPV_EVENT_START_FILE => MpvEvent::StartFile,
                MPV_EVENT_FILE_LOADED => MpvEvent::FileLoaded,
                MPV_EVENT_IDLE => MpvEvent::Idle,
                MPV_EVENT_VIDEO_RECONFIG => MpvEvent::VideoReconfig,
                MPV_EVENT_PLAYBACK_RESTART => MpvEvent::PlaybackRestart,
                MPV_EVENT_END_FILE => {
                    let (reason, error) = if ev.data.is_null() {
                        (0, 0)
                    } else {
                        let ef = &*(ev.data as *const mpv_event_end_file);
                        (ef.reason, ef.error)
                    };
                    MpvEvent::EndFile { reason, error }
                }
                MPV_EVENT_PROPERTY_CHANGE => {
                    if ev.data.is_null() {
                        return MpvEvent::None;
                    }
                    let prop = &*(ev.data as *const mpv_event_property);
                    let name = if prop.name.is_null() {
                        String::new()
                    } else {
                        CStr::from_ptr(prop.name).to_string_lossy().into_owned()
                    };
                    let value = property_data_to_json(prop.format, prop.data);
                    MpvEvent::PropertyChange { name, value }
                }
                _ => MpvEvent::Other(ev.event_id),
            }
        }
    }
}

impl Drop for MpvClient {
    fn drop(&mut self) {
        if !self.handle.is_null() {
            unsafe {
                mpv_terminate_destroy(self.handle);
            }
            self.handle = ptr::null_mut();
        }
    }
}

#[derive(Debug)]
pub enum MpvEvent {
    None,
    Shutdown,
    StartFile,
    FileLoaded,
    Idle,
    VideoReconfig,
    PlaybackRestart,
    EndFile { reason: c_int, error: c_int },
    PropertyChange { name: String, value: JsonValue },
    Other(c_int),
}

// --- OpenGL Render Context (Linux) --------------------------------------------------------

unsafe extern "C" fn render_update_trampoline(cb_ctx: *mut c_void) {
    if cb_ctx.is_null() {
        return;
    }
    let cb = unsafe { &*(cb_ctx as *const Box<dyn Fn() + Send + Sync>) };
    cb();
}

#[cfg(target_os = "linux")]
pub enum DisplayHandle {
    Wayland(*mut c_void),
    X11(*mut c_void),
    None,
}

/// Owned `mpv_render_context` bound to a `gtk4::GLArea`'s OpenGL context.
#[cfg(target_os = "linux")]
pub struct MpvRenderContext {
    ctx: *mut mpv_render_context,
    _client: Arc<MpvClient>,
    _callback_box: Option<*mut Box<dyn Fn() + Send + Sync>>,
}

#[cfg(target_os = "linux")]
unsafe extern "C" fn gl_get_proc_address(_ctx: *mut c_void, name: *const c_char) -> *mut c_void {
    unsafe { eglGetProcAddress(name) }
}

#[cfg(target_os = "linux")]
impl MpvRenderContext {
    pub fn create(
        client: Arc<MpvClient>,
        display: DisplayHandle,
        on_update: impl Fn() + Send + Sync + 'static,
    ) -> Result<Self, String> {
        let api_type = CString::new("opengl").unwrap();
        let mut gl_init = mpv_opengl_init_params {
            get_proc_address: Some(gl_get_proc_address),
            get_proc_address_ctx: ptr::null_mut(),
        };

        let mut params = vec![
            mpv_render_param {
                type_: MPV_RENDER_PARAM_API_TYPE,
                data: api_type.as_ptr() as *mut c_void,
            },
            mpv_render_param {
                type_: MPV_RENDER_PARAM_OPENGL_INIT_PARAMS,
                data: (&mut gl_init as *mut mpv_opengl_init_params).cast(),
            },
        ];

        match display {
            DisplayHandle::Wayland(ptr) if !ptr.is_null() => {
                params.push(mpv_render_param {
                    type_: MPV_RENDER_PARAM_WL_DISPLAY,
                    data: ptr,
                });
            }
            DisplayHandle::X11(ptr) if !ptr.is_null() => {
                params.push(mpv_render_param {
                    type_: MPV_RENDER_PARAM_X11_DISPLAY,
                    data: ptr,
                });
            }
            _ => {}
        }

        params.push(mpv_render_param {
            type_: MPV_RENDER_PARAM_INVALID,
            data: ptr::null_mut(),
        });

        let mut ctx: *mut mpv_render_context = ptr::null_mut();
        let err = unsafe { mpv_render_context_create(&mut ctx, client.raw(), params.as_mut_ptr()) };
        check_err(err)?;

        let boxed: Box<Box<dyn Fn() + Send + Sync>> = Box::new(Box::new(on_update));
        let raw_cb = Box::into_raw(boxed);
        unsafe {
            mpv_render_context_set_update_callback(ctx, Some(render_update_trampoline), raw_cb.cast());
        }

        Ok(Self {
            ctx,
            _client: client,
            _callback_box: Some(raw_cb),
        })
    }

    pub fn render(&self, width: i32, height: i32) {
        if self.ctx.is_null() || width <= 0 || height <= 0 {
            return;
        }
        unsafe {
            let mut fbo_id: c_int = 0;
            glGetIntegerv(GL_FRAMEBUFFER_BINDING, &mut fbo_id);

            let mut fbo = mpv_opengl_fbo {
                fbo: fbo_id,
                w: width,
                h: height,
                internal_format: 0,
            };
            let mut flip_y: c_int = 1;
            let mut params = [
                mpv_render_param {
                    type_: MPV_RENDER_PARAM_OPENGL_FBO,
                    data: (&mut fbo as *mut mpv_opengl_fbo).cast(),
                },
                mpv_render_param {
                    type_: MPV_RENDER_PARAM_FLIP_Y,
                    data: (&mut flip_y as *mut c_int).cast(),
                },
                mpv_render_param {
                    type_: MPV_RENDER_PARAM_INVALID,
                    data: ptr::null_mut(),
                },
            ];
            let _ = mpv_render_context_render(self.ctx, params.as_mut_ptr());
        }
    }
}

#[cfg(target_os = "linux")]
impl Drop for MpvRenderContext {
    fn drop(&mut self) {
        if !self.ctx.is_null() {
            unsafe {
                mpv_render_context_set_update_callback(self.ctx, None, ptr::null_mut());
                mpv_render_context_free(self.ctx);
            }
            self.ctx = ptr::null_mut();
        }
        if let Some(raw_cb) = self._callback_box.take() {
            unsafe {
                drop(Box::from_raw(raw_cb));
            }
        }
    }
}

// --- Software Render Context (Windows / macOS / cross-platform) ---------------------------

/// Owned `mpv_render_context` using `MPV_RENDER_API_TYPE_SW` (`"sw"`).
///
/// Renders scaled video frames (with hardware decoding via `hwdec=auto-copy`) directly into
/// caller-provided 32-bit pixel buffers (`"bgr0"` for Direct2D or `"rgb0"` for CoreGraphics).
pub struct MpvSwRenderContext {
    ctx: *mut mpv_render_context,
    _client: Arc<MpvClient>,
    _callback_box: Option<*mut Box<dyn Fn() + Send + Sync>>,
}

// SAFETY: `mpv_render_context` with `MPV_RENDER_API_TYPE_SW` has no thread-bound GL context;
// external synchronization (`Mutex`) guards concurrent calls to `render()` and `drop()`.
unsafe impl Send for MpvSwRenderContext {}

impl MpvSwRenderContext {
    pub fn create(
        client: Arc<MpvClient>,
        on_update: impl Fn() + Send + Sync + 'static,
    ) -> Result<Self, String> {
        let api_type = CString::new("sw").unwrap();
        let mut params = [
            mpv_render_param {
                type_: MPV_RENDER_PARAM_API_TYPE,
                data: api_type.as_ptr() as *mut c_void,
            },
            mpv_render_param {
                type_: MPV_RENDER_PARAM_INVALID,
                data: ptr::null_mut(),
            },
        ];

        let mut ctx: *mut mpv_render_context = ptr::null_mut();
        let err = unsafe { mpv_render_context_create(&mut ctx, client.raw(), params.as_mut_ptr()) };
        check_err(err)?;

        let boxed: Box<Box<dyn Fn() + Send + Sync>> = Box::new(Box::new(on_update));
        let raw_cb = Box::into_raw(boxed);
        unsafe {
            mpv_render_context_set_update_callback(
                ctx,
                Some(render_update_trampoline),
                raw_cb.cast(),
            );
        }

        Ok(Self {
            ctx,
            _client: client,
            _callback_box: Some(raw_cb),
        })
    }

    /// Renders the latest video frame into `pixels` (must have length `>= stride * height`).
    /// `pixel_format` is a 4-byte-per-pixel mpv SW format such as `"bgr0"` or `"rgb0"`.
    pub fn render(
        &self,
        width: i32,
        height: i32,
        stride: usize,
        pixel_format: &CStr,
        pixels: &mut [u8],
    ) -> bool {
        if self.ctx.is_null() || width <= 0 || height <= 0 {
            return false;
        }
        let needed = stride.saturating_mul(height as usize);
        if pixels.len() < needed {
            return false;
        }

        let mut size: [c_int; 2] = [width, height];
        let mut stride_val: usize = stride;
        let mut block: c_int = 0;
        let mut params = [
            mpv_render_param {
                type_: MPV_RENDER_PARAM_SW_SIZE,
                data: (&mut size as *mut [c_int; 2]).cast(),
            },
            mpv_render_param {
                type_: MPV_RENDER_PARAM_SW_FORMAT,
                data: pixel_format.as_ptr() as *mut c_void,
            },
            mpv_render_param {
                type_: MPV_RENDER_PARAM_SW_STRIDE,
                data: (&mut stride_val as *mut usize).cast(),
            },
            mpv_render_param {
                type_: MPV_RENDER_PARAM_SW_POINTER,
                data: pixels.as_mut_ptr().cast(),
            },
            mpv_render_param {
                type_: MPV_RENDER_PARAM_BLOCK_FOR_TARGET_TIME,
                data: (&mut block as *mut c_int).cast(),
            },
            mpv_render_param {
                type_: MPV_RENDER_PARAM_INVALID,
                data: ptr::null_mut(),
            },
        ];

        let err = unsafe { mpv_render_context_render(self.ctx, params.as_mut_ptr()) };
        err >= 0
    }
}

impl Drop for MpvSwRenderContext {
    fn drop(&mut self) {
        if !self.ctx.is_null() {
            unsafe {
                mpv_render_context_set_update_callback(self.ctx, None, ptr::null_mut());
                mpv_render_context_free(self.ctx);
            }
            self.ctx = ptr::null_mut();
        }
        if let Some(raw_cb) = self._callback_box.take() {
            unsafe {
                drop(Box::from_raw(raw_cb));
            }
        }
    }
}

// --- Helpers ------------------------------------------------------------------------------

pub fn error_string(code: c_int) -> String {
    unsafe {
        let p = mpv_error_string(code);
        if p.is_null() {
            format!("mpv error {code}")
        } else {
            CStr::from_ptr(p).to_string_lossy().into_owned()
        }
    }
}

fn check_err(code: c_int) -> Result<(), String> {
    if code >= 0 {
        Ok(())
    } else {
        Err(error_string(code))
    }
}

unsafe fn property_data_to_json(format: c_int, data: *mut c_void) -> JsonValue {
    if data.is_null() {
        return JsonValue::Null;
    }
    unsafe {
        match format {
            MPV_FORMAT_NONE => JsonValue::Null,
            MPV_FORMAT_STRING | MPV_FORMAT_OSD_STRING => {
                let s_ptr = *(data as *const *const c_char);
                if s_ptr.is_null() {
                    JsonValue::Null
                } else {
                    JsonValue::String(CStr::from_ptr(s_ptr).to_string_lossy().into_owned())
                }
            }
            MPV_FORMAT_FLAG => {
                let flag = *(data as *const c_int);
                JsonValue::Bool(flag != 0)
            }
            MPV_FORMAT_INT64 => {
                let val = *(data as *const i64);
                JsonValue::from(val)
            }
            MPV_FORMAT_DOUBLE => {
                let val = *(data as *const c_double);
                serde_json::Number::from_f64(val)
                    .map_or(JsonValue::Null, JsonValue::Number)
            }
            MPV_FORMAT_NODE => {
                let node = &*(data as *const mpv_node);
                mpv_node_to_json(node)
            }
            _ => JsonValue::Null,
        }
    }
}

unsafe fn mpv_node_to_json(node: &mpv_node) -> JsonValue {
    unsafe {
        match node.format {
            MPV_FORMAT_NONE => JsonValue::Null,
            MPV_FORMAT_STRING | MPV_FORMAT_OSD_STRING => {
                if node.u.string.is_null() {
                    JsonValue::Null
                } else {
                    JsonValue::String(CStr::from_ptr(node.u.string).to_string_lossy().into_owned())
                }
            }
            MPV_FORMAT_FLAG => JsonValue::Bool(node.u.flag != 0),
            MPV_FORMAT_INT64 => JsonValue::from(node.u.int64),
            MPV_FORMAT_DOUBLE => serde_json::Number::from_f64(node.u.double_)
                .map_or(JsonValue::Null, JsonValue::Number),
            MPV_FORMAT_NODE_ARRAY => {
                if node.u.list.is_null() {
                    return JsonValue::Array(Vec::new());
                }
                let list = &*node.u.list;
                let count = list.num.max(0) as usize;
                let mut out = Vec::with_capacity(count);
                for i in 0..count {
                    let item = &*list.values.add(i);
                    out.push(mpv_node_to_json(item));
                }
                JsonValue::Array(out)
            }
            MPV_FORMAT_NODE_MAP => {
                if node.u.list.is_null() {
                    return JsonValue::Object(Map::new());
                }
                let list = &*node.u.list;
                let count = list.num.max(0) as usize;
                let mut map = Map::with_capacity(count);
                for i in 0..count {
                    let key_ptr = *list.keys.add(i);
                    if key_ptr.is_null() {
                        continue;
                    }
                    let key = CStr::from_ptr(key_ptr).to_string_lossy().into_owned();
                    let val = mpv_node_to_json(&*list.values.add(i));
                    map.insert(key, val);
                }
                JsonValue::Object(map)
            }
            _ => JsonValue::Null,
        }
    }
}

/// Resolves the native Wayland (`wl_display*`) or X11 (`Display*`) handle from GTK 4's default
/// `gdk::Display` via dynamic symbol lookup, enabling hardware-accelerated zero-copy EGL sharing.
#[cfg(target_os = "linux")]
pub fn resolve_gdk_display_handle(display: &gtk4::gdk::Display) -> DisplayHandle {
    use gtk4::glib::object::ObjectType;
    use gtk4::prelude::ObjectExt;

    let type_name = display.type_().name();
    let display_ptr: *mut c_void = display.as_ptr().cast();
    if display_ptr.is_null() {
        return DisplayHandle::None;
    }

    unsafe {
        if type_name == "GdkWaylandDisplay" {
            let sym = CString::new("gdk_wayland_display_get_wl_display").unwrap();
            let func = libc::dlsym(libc::RTLD_DEFAULT, sym.as_ptr());
            if !func.is_null() {
                let getter: unsafe extern "C" fn(*mut c_void) -> *mut c_void =
                    std::mem::transmute(func);
                let wl = getter(display_ptr);
                if !wl.is_null() {
                    return DisplayHandle::Wayland(wl);
                }
            }
        } else if type_name == "GdkX11Display" {
            let sym = CString::new("gdk_x11_display_get_xdisplay").unwrap();
            let func = libc::dlsym(libc::RTLD_DEFAULT, sym.as_ptr());
            if !func.is_null() {
                let getter: unsafe extern "C" fn(*mut c_void) -> *mut c_void =
                    std::mem::transmute(func);
                let x11 = getter(display_ptr);
                if !x11.is_null() {
                    return DisplayHandle::X11(x11);
                }
            }
        }
    }
    DisplayHandle::None
}
