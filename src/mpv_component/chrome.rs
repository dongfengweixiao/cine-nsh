//! GTK4 window chrome integration: `gtk::WindowControls` styling/visibility and the
//! native GTK overlay Main Menu button hosted in the exact same `gtk::Overlay` layer.

use std::{cell::RefCell, rc::Rc, sync::Once};

use gtk4::{self as gtk, glib, prelude::*};
use nsh_platform_linux::ComponentContext;
use serde_json::json;

use crate::i18n::tr_sys;

static WINDOW_CONTROLS_CSS_ONCE: Once = Once::new();

pub(super) const HEADER_BAR_HEIGHT: i32 = 46;
pub(super) const MENU_BUTTON_SIZE: i32 = 34;

pub(super) type OverlayMenuSlot = Rc<RefCell<Option<(glib::WeakRef<gtk::Overlay>, gtk::Button)>>>;

/// Overrides NSH's default `windowcontrols button:hover` rectangular highlight so GTK's
/// native minimize/maximize/close controls render clean Libadwaita-style circles alongside
/// Cine NSH's overlay Main Menu button.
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

windowcontrols.cine-chrome-hidden {
  opacity: 0;
}

button.cine-main-menu-btn {
  min-width: 34px;
  min-height: 34px;
  padding: 0;
  margin: 0;
  border-radius: 9999px;
  background-color: transparent;
  background-image: none;
  border: none;
  box-shadow: none;
  outline: none;
  color: #ffffff;
  transition: background-color 150ms ease, opacity 150ms ease;
}

button.cine-main-menu-btn > image {
  color: #ffffff;
  -gtk-icon-size: 16px;
}

button.cine-main-menu-btn:hover,
button.cine-main-menu-btn.cine-menu-open {
  background-color: rgba(255, 255, 255, 0.20);
}

button.cine-main-menu-btn:active {
  background-color: rgba(255, 255, 255, 0.30);
}

button.cine-main-menu-btn:backdrop {
  opacity: 0.65;
}

button.cine-main-menu-btn.cine-chrome-dimmed {
  opacity: 0.38;
}

button.cine-main-menu-btn.cine-chrome-hidden {
  opacity: 0;
}

window.nsh-window.csd:not(.maximized):not(.fullscreen):not(.tiled):not(.solid-csd) {
  border-radius: 12px;
}

window.nsh-window.csd:not(.maximized):not(.fullscreen):not(.tiled):not(.solid-csd) > overlay {
  border-radius: 12px;
}

window.nsh-window.csd.maximized > overlay,
window.nsh-window.csd.fullscreen > overlay,
window.nsh-window.csd.tiled > overlay,
window.nsh-window.solid-csd > overlay {
  border-radius: 0;
}
";

#[derive(Debug, Clone)]
pub(super) struct ChromeSyncState {
    pub visible: bool,
    pub fullscreen: bool,
    pub menu_open: bool,
    pub menu_dimmed: bool,
    pub menu_tooltip: String,
}

impl Default for ChromeSyncState {
    fn default() -> Self {
        Self {
            visible: true,
            fullscreen: false,
            menu_open: false,
            menu_dimmed: false,
            menu_tooltip: tr_sys("Main Menu"),
        }
    }
}

pub(super) fn strip_icon_and_menu_from_layout(layout: &str) -> String {
    let clean_side = |side: &str| -> String {
        side.split(',')
            .map(str::trim)
            .filter(|t| !t.is_empty() && *t != "icon" && *t != "menu" && *t != "appmenu")
            .collect::<Vec<_>>()
            .join(",")
    };
    if let Some((left, right)) = layout.split_once(':') {
        format!("{}:{}", clean_side(left), clean_side(right))
    } else {
        clean_side(layout)
    }
}

pub(super) fn fullscreen_decoration_layout(base: &str) -> &'static str {
    let left_side = base.split_once(':').map(|(l, _)| l).unwrap_or("");
    if left_side.contains("close") {
        "close:"
    } else {
        ":close"
    }
}

pub(super) fn collect_window_controls(widget: &gtk::Widget, out: &mut Vec<gtk::WindowControls>) {
    if let Ok(wc) = widget.clone().downcast::<gtk::WindowControls>() {
        out.push(wc);
    }
    let mut child = widget.first_child();
    while let Some(c) = child {
        collect_window_controls(&c, out);
        child = c.next_sibling();
    }
}

pub(super) fn install_window_controls_css() {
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
        // Strip `icon` / `menu` from gtk-decoration-layout so KDE/XFCE desktops do not paint
        // a stray app icon at the top-left of the custom header bar.
        if let Some(gtk_settings) = gtk::Settings::default()
            && let Some(layout) = gtk_settings.gtk_decoration_layout()
        {
            let cleaned = strip_icon_and_menu_from_layout(&layout);
            if cleaned != layout.as_str() {
                gtk_settings.set_gtk_decoration_layout(Some(&cleaned));
            }
        }
    });
}

pub(super) fn apply_menu_button_state(btn: &gtk::Button, state: &ChromeSyncState) {
    btn.set_tooltip_text(Some(&state.menu_tooltip));
    if state.menu_open {
        btn.add_css_class("cine-menu-open");
    } else {
        btn.remove_css_class("cine-menu-open");
    }
    if state.menu_dimmed {
        btn.add_css_class("cine-chrome-dimmed");
    } else {
        btn.remove_css_class("cine-chrome-dimmed");
    }
    if state.visible {
        btn.remove_css_class("cine-chrome-hidden");
        btn.set_opacity(1.0);
        btn.set_can_target(!state.menu_dimmed);
        btn.set_sensitive(!state.menu_dimmed);
        btn.set_visible(true);
    } else {
        btn.add_css_class("cine-chrome-hidden");
        btn.set_opacity(0.0);
        btn.set_can_target(false);
        btn.set_sensitive(false);
        btn.set_visible(false);
    }
}

/// Mounts the Main Menu `gtk::Button` directly in the same `gtk::Overlay` that hosts
/// GTK's native `gtk::WindowControls` (minimize/maximize/close), positioning it synchronously
/// inside `get-child-position` so resizing the window can never cause overlap or lag.
pub(super) fn ensure_overlay_menu_button(
    win: &gtk::Window,
    slot: &OverlayMenuSlot,
    chrome_state: &Rc<RefCell<ChromeSyncState>>,
    ctx: &ComponentContext,
) -> bool {
    if let Some(child) = win.child()
        && let Ok(top_overlay) = child.downcast::<gtk::Overlay>()
    {
        top_overlay.set_overflow(gtk::Overflow::Hidden);
    }
    if slot.borrow().is_some() {
        return true;
    }
    let mut controls = Vec::new();
    collect_window_controls(win.upcast_ref::<gtk::Widget>(), &mut controls);
    let Some(overlay) = controls
        .iter()
        .find_map(|wc| wc.parent().and_then(|p| p.downcast::<gtk::Overlay>().ok()))
    else {
        return false;
    };
    overlay.set_overflow(gtk::Overflow::Hidden);

    let icon = gtk::Image::from_icon_name("open-menu-symbolic");
    icon.set_pixel_size(16);

    let btn = gtk::Button::new();
    btn.set_child(Some(&icon));
    btn.add_css_class("cine-main-menu-btn");
    btn.set_focusable(false);
    btn.set_cursor_from_name(Some("pointer"));
    btn.set_halign(gtk::Align::Fill);
    btn.set_valign(gtk::Align::Fill);

    {
        let ctx_click = ctx.clone();
        btn.connect_clicked(move |_| {
            ctx_click.emit("toggle_main_menu", json!({}));
        });
    }

    {
        let motion = gtk::EventControllerMotion::new();
        let ctx_enter = ctx.clone();
        motion.connect_enter(move |_, _, _| {
            ctx_enter.emit("chrome_hover", json!({ "hovered": true }));
        });
        let ctx_leave = ctx.clone();
        motion.connect_leave(move |_| {
            ctx_leave.emit("chrome_hover", json!({ "hovered": false }));
        });
        btn.add_controller(motion);
    }

    {
        let btn_ref = btn.clone();
        overlay.connect_get_child_position(move |ov, widget| {
            if widget != btn_ref.upcast_ref::<gtk::Widget>() {
                return None;
            }
            let ow = ov.width();
            if ow <= 0 {
                return None;
            }
            let right_side = if ov.direction() == gtk::TextDirection::Rtl {
                gtk::PackType::Start
            } else {
                gtk::PackType::End
            };
            let mut right_controls_w = 0;
            let mut child = ov.first_child();
            while let Some(c) = child {
                if let Ok(wc) = c.clone().downcast::<gtk::WindowControls>()
                    && wc.side() == right_side
                    && wc.is_visible()
                    && !wc.is_empty()
                {
                    right_controls_w = wc.measure(gtk::Orientation::Horizontal, -1).1.max(0);
                    break;
                }
                child = c.next_sibling();
            }
            let x = if right_controls_w > 0 {
                (ow - right_controls_w - MENU_BUTTON_SIZE).max(0)
            } else {
                (ow - 8 - MENU_BUTTON_SIZE).max(0)
            };
            let y = (HEADER_BAR_HEIGHT - MENU_BUTTON_SIZE) / 2;
            Some(gtk::gdk::Rectangle::new(
                x,
                y,
                MENU_BUTTON_SIZE,
                MENU_BUTTON_SIZE,
            ))
        });
    }

    for wc in &controls {
        let ov_weak = overlay.downgrade();
        wc.connect_empty_notify(move |_| {
            if let Some(ov) = ov_weak.upgrade() {
                ov.queue_allocate();
            }
        });
        let ov_weak = overlay.downgrade();
        wc.connect_visible_notify(move |_| {
            if let Some(ov) = ov_weak.upgrade() {
                ov.queue_allocate();
            }
        });
        let ov_weak = overlay.downgrade();
        wc.connect_notify_local(Some("decoration-layout"), move |_, _| {
            if let Some(ov) = ov_weak.upgrade() {
                ov.queue_allocate();
            }
        });
    }

    apply_menu_button_state(&btn, &chrome_state.borrow());
    overlay.add_overlay(&btn);
    overlay.queue_allocate();
    *slot.borrow_mut() = Some((overlay.downgrade(), btn));
    ctx.emit("native_menu_ready", json!({ "mounted": true }));
    true
}
