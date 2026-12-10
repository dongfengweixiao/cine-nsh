//! Cross-platform `libmpv` native components for NSH (`"cine/mpv"` and `"cine/thumb"`).
//!
//! - **Linux**: `gtk4::GLArea` + `gtk4::GraphicsOffload` + `libmpv` OpenGL zero-copy renderer.
//! - **Windows**: Direct2D (`ID2D1DeviceContext`) + `libmpv` software render (`hwdec=auto-copy`).
//! - **macOS**: AppKit pass-through `NSView` / `CALayer` + `libmpv` software render (`hwdec=auto-copy`).

mod core;
mod events;

#[cfg(target_os = "linux")]
mod chrome;
#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "linux")]
mod screenshot;
#[cfg(target_os = "linux")]
mod thumbnail;

#[cfg(target_os = "windows")]
mod windows;

#[cfg(target_os = "macos")]
mod macos;

pub const MPV_COMPONENT_NAME: &str = "cine/mpv";
pub const THUMB_COMPONENT_NAME: &str = "cine/thumb";

#[cfg(target_os = "linux")]
pub use self::linux::register_mpv_component;
#[cfg(target_os = "macos")]
pub use self::macos::register_mpv_component;
#[cfg(target_os = "windows")]
pub use self::windows::register_mpv_component;
