//! Off-screen / CLI `--screenshot` PNG capture helper for GTK4 windows.

use std::{cell::RefCell, path::PathBuf, rc::Rc, time::Duration};

use gtk4::{self as gtk, glib, prelude::*};

fn capture_window_png(window: &gtk::Window, path: &std::path::Path) -> Result<(), String> {
    let child = window.child().ok_or("window has no child")?;
    let (w, h) = (window.width(), window.height());
    if w <= 0 || h <= 0 {
        return Err(format!("invalid window size {w}x{h}"));
    }
    window.allocate(w, h, -1, None);
    let (cw, ch) = (child.width().max(1), child.height().max(1));
    let scale = f64::from(window.scale_factor().max(1));
    let snapshot = gtk::Snapshot::new();
    snapshot.scale(scale as f32, scale as f32);
    let origin = child
        .compute_point(window, &gtk::graphene::Point::zero())
        .unwrap_or_else(gtk::graphene::Point::zero);
    snapshot.translate(&gtk::graphene::Point::new(-origin.x(), -origin.y()));
    window.snapshot_child(&child, &snapshot);
    let (pw, ph) = (
        (f64::from(cw) * scale) as f32,
        (f64::from(ch) * scale) as f32,
    );
    let node = snapshot.to_node().ok_or("snapshot produced null node")?;
    let renderer = window.renderer().ok_or("window has no GSK renderer")?;
    let bounds = gtk::graphene::Rect::new(0.0, 0.0, pw, ph);
    let texture = renderer.render_texture(&node, Some(&bounds));
    if let Some(parent) = path.parent()
        && !parent.as_os_str().is_empty()
    {
        let _ = std::fs::create_dir_all(parent);
    }
    let bytes = texture.save_to_png_bytes();
    std::fs::write(path, bytes.as_ref()).map_err(|e| format!("write png: {e}"))
}

pub(super) fn schedule_screenshot_capture(area: &gtk::GLArea, path: PathBuf, has_media: bool) {
    let weak_area = area.downgrade();
    let done = Rc::new(RefCell::new(false));
    let frames = Rc::new(RefCell::new(0u32));
    let min_frames: u32 = 120;

    let finish = {
        let weak_area = weak_area.clone();
        let done = Rc::clone(&done);
        let path = path.clone();
        Rc::new(move || {
            if *done.borrow() {
                return;
            }
            *done.borrow_mut() = true;
            let Some(area) = weak_area.upgrade() else {
                return;
            };
            if let Some(win) = area.root().and_then(|r| r.downcast::<gtk::Window>().ok()) {
                match capture_window_png(&win, &path) {
                    Ok(()) => log::info!("Saved screenshot to {}", path.display()),
                    Err(e) => log::error!("Screenshot failed: {e}"),
                }
                if let Some(app) = win.application() {
                    app.quit();
                } else {
                    win.close();
                }
            }
        })
    };

    // Drive redraws so we reach `min_frames` even when window is unfocused.
    let finish_tick = Rc::clone(&finish);
    let done_tick = Rc::clone(&done);
    let frames_tick = Rc::clone(&frames);
    let weak_tick = weak_area.clone();
    glib::timeout_add_local(Duration::from_millis(16), move || {
        if *done_tick.borrow() {
            return glib::ControlFlow::Break;
        }
        let Some(area) = weak_tick.upgrade() else {
            return glib::ControlFlow::Break;
        };
        if let Some(win) = area.root().and_then(|r| r.downcast::<gtk::Window>().ok())
            && win.width() > 0
            && win.height() > 0
        {
            let mut f = frames_tick.borrow_mut();
            *f += 1;
            if *f >= min_frames {
                drop(f);
                finish_tick();
                return glib::ControlFlow::Break;
            }
            if let Some(child) = win.child() {
                child.queue_draw();
            }
        }
        glib::ControlFlow::Continue
    });

    // Hard fallback timeout so `--screenshot` always exits promptly.
    let fallback_ms = if has_media { 5500 } else { 4000 };
    glib::timeout_add_local_once(Duration::from_millis(fallback_ms), move || {
        finish();
    });
}
