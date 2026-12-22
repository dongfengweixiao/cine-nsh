//! Lightweight secondary libmpv OpenGL component for Seek Bar Thumbnail Preview (Linux).

use std::{cell::RefCell, rc::Rc, sync::Arc};

use gtk4::{self as gtk, glib, prelude::*};
use nsh_core::JsonValue;
use nsh_platform_linux::{ComponentContext, NativeComponent};

use super::{core::ThumbCore, linux::attach_mpv_render_context};
use crate::mpv_ffi::MpvRenderContext;

pub struct ThumbPreviewComponent {
    gl_area: gtk::GLArea,
    render_ctx: Rc<RefCell<Option<MpvRenderContext>>>,
    core: Option<ThumbCore>,
}

impl ThumbPreviewComponent {
    pub(super) fn new(_ctx: ComponentContext) -> Self {
        let core = match ThumbCore::new() {
            Ok(c) => Some(c),
            Err(e) => {
                log::warn!("Failed to initialize thumbnail preview libmpv: {e}");
                None
            }
        };

        let gl_area = gtk::GLArea::new();
        gl_area.set_hexpand(true);
        gl_area.set_vexpand(true);
        gl_area.set_auto_render(false);
        gl_area.set_can_target(false);

        let render_ctx: Rc<RefCell<Option<MpvRenderContext>>> = Rc::new(RefCell::new(None));

        if let Some(client_ref) = core.as_ref().map(|c| Arc::clone(&c.client)) {
            let render_ctx_ref = Rc::clone(&render_ctx);
            gl_area.connect_realize(move |area| {
                if let Ok(rctx) = attach_mpv_render_context(area, Arc::clone(&client_ref)) {
                    *render_ctx_ref.borrow_mut() = Some(rctx);
                }
            });
        }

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

        {
            let render_ctx_ref = Rc::clone(&render_ctx);
            gl_area.connect_unrealize(move |area| {
                area.make_current();
                render_ctx_ref.borrow_mut().take();
            });
        }

        Self {
            gl_area,
            render_ctx,
            core,
        }
    }
}

impl NativeComponent for ThumbPreviewComponent {
    fn widget(&self) -> gtk::Widget {
        self.gl_area.clone().upcast()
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

impl Drop for ThumbPreviewComponent {
    fn drop(&mut self) {
        if let Some(core) = self.core.as_mut() {
            core.shutdown();
        }
        if self.gl_area.is_realized() {
            self.gl_area.make_current();
        }
        self.render_ctx.borrow_mut().take();
    }
}
