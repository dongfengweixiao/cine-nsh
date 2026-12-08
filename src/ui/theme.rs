//! Visual design tokens and reusable styled primitives for Cine's dark cinema UI.

use nsh_core::prelude::*;

// Palette (aligned with original Cine's `src/style.css`)
pub const BG_CANVAS: u32 = 0x050506;
pub const BG_START_BOTTOM: u32 = 0x0C0C0E;
pub const BG_SURFACE: u32 = 0x16171B;
pub const BG_ELEVATED: u32 = 0x1F2026;
pub const BG_HOVER: u32 = 0x2C2E36;
pub const BG_ACTIVE: u32 = 0x383A44;
pub const BORDER_SUBTLE: u32 = 0x2E3038;

pub const CINE_LIGHT_PILL: u32 = 0xE5E5E5;
pub const CINE_LIGHT_PILL_HOVER: u32 = 0xFFFFFF;
pub const CINE_LIGHT_PILL_FG: u32 = 0x0A0A0C;

pub const ACCENT: u32 = 0x3584E4;
pub const ACCENT_HOVER: u32 = 0x4A96F0;
pub const ACCENT_SOFT: u32 = 0x1E3A5F;
pub const DESTRUCTIVE: u32 = 0xE01B24;
pub const DESTRUCTIVE_HOVER: u32 = 0xF0353E;

pub const TEXT_PRIMARY: u32 = 0xE5E5E5;
pub const TEXT_SECONDARY: u32 = 0xA6ADBE;
pub const TEXT_MUTED: u32 = 0x767E92;

pub fn c_rgb(hex: u32) -> Hsla {
    rgb(hex).to_hsla()
}

pub fn c_rgba(hex: u32, alpha: f32) -> Hsla {
    rgb(hex).to_hsla().opacity(alpha)
}

pub fn osd_bg() -> Hsla {
    c_rgba(0x0E1016, 0.84)
}

pub fn popover_bg() -> Hsla {
    c_rgba(0x181A22, 0.96)
}

pub fn modal_backdrop_bg() -> Hsla {
    c_rgba(0x000000, 0.66)
}

pub fn separator_line() -> View {
    view().w_full().h(px(1.0)).bg(c_rgba(0xFFFFFF, 0.08))
}

/// Circular translucent icon button used across the OSD playback bar.
pub fn osd_icon_button(
    icon_el: impl IntoElement,
    label: impl Into<String>,
    active: impl IntoReactive<bool>,
    on_click: impl Fn() + 'static,
) -> View {
    let active = active.into_reactive();
    view()
        .w(px(36.0))
        .h(px(36.0))
        .rounded_full()
        .flex()
        .items_center()
        .justify_center()
        .cursor_pointer()
        .bg(move || {
            if active.get() {
                c_rgba(ACCENT, 0.88)
            } else {
                c_rgba(0xFFFFFF, 0.0)
            }
        })
        .hover(|s| s.bg(c_rgba(0xFFFFFF, 0.16)))
        .active(|s| s.bg(c_rgba(0xFFFFFF, 0.24)))
        .role(AccessibilityRole::Button)
        .label(label.into())
        .on_press(move |_: &PressEvent| on_click())
        .child(icon_el)
}

/// Primary pill button aligned with Cine's light `#e5e5e5` suggested-action style.
pub fn primary_pill_button(label: impl Into<String>, on_click: impl Fn() + 'static) -> View {
    let label_str = label.into();
    view()
        .px(px(20.0))
        .py(px(10.0))
        .rounded_full()
        .bg(c_rgb(CINE_LIGHT_PILL))
        .hover(|s| s.bg(c_rgb(CINE_LIGHT_PILL_HOVER)))
        .active(|s| s.bg(c_rgb(0xCCCCCC)))
        .flex()
        .items_center()
        .justify_center()
        .cursor_pointer()
        .role(AccessibilityRole::Button)
        .label(label_str.clone())
        .on_press(move |_: &PressEvent| on_click())
        .child(
            text(label_str)
                .text_color(c_rgb(CINE_LIGHT_PILL_FG))
                .text_size(px(14.0))
                .font_weight(FontWeight::SEMIBOLD),
        )
}

/// Secondary muted pill button (e.g. "Open Folder", "Open URL").
pub fn secondary_pill_button(label: impl Into<String>, on_click: impl Fn() + 'static) -> View {
    let label_str = label.into();
    view()
        .px(px(20.0))
        .py(px(10.0))
        .rounded_full()
        .bg(c_rgba(0xFFFFFF, 0.14))
        .hover(|s| s.bg(c_rgba(0xFFFFFF, 0.19)))
        .active(|s| s.bg(c_rgba(0xFFFFFF, 0.25)))
        .flex()
        .items_center()
        .justify_center()
        .cursor_pointer()
        .role(AccessibilityRole::Button)
        .label(label_str.clone())
        .on_press(move |_: &PressEvent| on_click())
        .child(
            text(label_str)
                .text_color(c_rgb(TEXT_PRIMARY))
                .text_size(px(14.0))
                .font_weight(FontWeight::MEDIUM),
        )
}

/// Compact menu row inside popovers and context menus.
pub fn menu_action_row(
    label: impl Into<String>,
    shortcut: Option<&'static str>,
    selected: bool,
    on_click: impl Fn() + 'static,
) -> View {
    let label_str = label.into();
    let a11y = label_str.clone();
    let row = view()
        .w_full()
        .px(px(12.0))
        .py(px(8.0))
        .rounded_lg()
        .flex()
        .flex_row()
        .items_center()
        .justify_between()
        .gap(px(12.0))
        .cursor_pointer()
        .bg(if selected {
            c_rgba(ACCENT, 0.25)
        } else {
            c_rgba(0xFFFFFF, 0.0)
        })
        .hover(|s| s.bg(c_rgba(0xFFFFFF, 0.12)))
        .active(|s| s.bg(c_rgba(0xFFFFFF, 0.18)))
        .role(AccessibilityRole::Button)
        .label(a11y)
        .on_press(move |_: &PressEvent| on_click())
        .child(
            view()
                .flex()
                .flex_row()
                .items_center()
                .gap(px(8.0))
                .flex_1()
                .child(
                    text(if selected { "●" } else { " " })
                        .text_size(px(10.0))
                        .text_color(c_rgb(ACCENT)),
                )
                .child(
                    text(label_str)
                        .text_size(px(13.0))
                        .text_color(c_rgb(TEXT_PRIMARY))
                        .truncate(),
                ),
        );

    if let Some(sc) = shortcut {
        row.child(
            text(sc)
                .text_size(px(11.0))
                .text_color(c_rgb(TEXT_MUTED)),
        )
    } else {
        row
    }
}

/// Floating popover card container.
pub fn popover_card(width: f32) -> View {
    view()
        .w(px(width))
        .p(px(8.0))
        .rounded_xl()
        .bg(popover_bg())
        .border_1()
        .border_color(c_rgba(0xFFFFFF, 0.12))
        .flex()
        .flex_col()
        .gap(px(3.0))
        .on_press(|_: &PressEvent| {})
}
