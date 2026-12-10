//! Reusable UI primitives shared across Start Page, OSD controls, popovers, options, and dialogs.

use nsh_base::{input, switch};
use nsh_core::prelude::*;

use crate::{
    state::CineState,
    ui::{
        icons::{Icon, icon},
        theme::{
            ACCENT, ACCENT_STANDALONE, ADW_CARD_BG, BG_CANVAS, CINE_LIGHT_PILL,
            CINE_LIGHT_PILL_FG, CINE_LIGHT_PILL_HOVER, DESTRUCTIVE, DESTRUCTIVE_FG,
            DESTRUCTIVE_HOVER, TEXT_MUTED, TEXT_PRIMARY, TEXT_SECONDARY, c_rgb, c_rgba,
            drop_shadow, modal_backdrop_bg, popover_bg,
        },
    },
};

// --- Buttons ---------------------------------------------------------------------------------

/// Circular translucent icon button used across the OSD playback bar & header.
pub fn osd_icon_button(
    icon_el: impl IntoElement,
    label: impl Into<String>,
    active: impl IntoReactive<bool>,
    on_click: impl Fn() + 'static,
) -> View {
    let active = active.into_reactive();
    view()
        .w(px(34.0))
        .h(px(34.0))
        .rounded_full()
        .flex()
        .items_center()
        .justify_center()
        .cursor_pointer()
        .bg(move || {
            if active.get() {
                c_rgba(0xFFFFFF, 0.20)
            } else {
                c_rgba(0xFFFFFF, 0.0)
            }
        })
        .hover(|s| s.bg(c_rgba(0xFFFFFF, 0.20)))
        .active(|s| s.bg(c_rgba(0xFFFFFF, 0.30)))
        .role(AccessibilityRole::Button)
        .label(label.into())
        .on_press(move |_: &PressEvent| on_click())
        .child(icon_el)
}

/// OSD toggle button (`shuffle`, `loop`, `ab-loop`):
/// - `checked`: frosted translucent circle with subtle `1px` white rim
/// - `accent_a_loop`: accent blue tint & border when only A-point is set
pub fn osd_toggle_button(
    icon_el: impl IntoElement,
    label: impl Into<String>,
    checked: impl IntoReactive<bool>,
    accent_a_loop: impl IntoReactive<bool>,
    on_click: impl Fn() + 'static,
) -> View {
    let checked_bg = checked.into_reactive();
    let checked_bd = checked_bg.clone();
    let accent_bg = accent_a_loop.into_reactive();
    let accent_bd = accent_bg.clone();
    view()
        .w(px(34.0))
        .h(px(34.0))
        .rounded_full()
        .flex()
        .items_center()
        .justify_center()
        .cursor_pointer()
        .bg(move || {
            if accent_bg.get() {
                c_rgba(ACCENT, 0.25)
            } else if checked_bg.get() {
                c_rgba(0xFFFFFF, 0.22)
            } else {
                c_rgba(0xFFFFFF, 0.0)
            }
        })
        .border_1()
        .border_color(move || {
            if accent_bd.get() {
                c_rgba(ACCENT_STANDALONE, 0.50)
            } else if checked_bd.get() {
                c_rgba(0xFFFFFF, 0.25)
            } else {
                c_rgba(0xFFFFFF, 0.0)
            }
        })
        .hover(|s| s.bg(c_rgba(0xFFFFFF, 0.20)))
        .active(|s| s.bg(c_rgba(0xFFFFFF, 0.30)))
        .role(AccessibilityRole::Button)
        .label(label.into())
        .on_press(move |_: &PressEvent| on_click())
        .child(icon_el)
}

/// Primary pill button (`suggested-action` style, `44px` height).
pub fn primary_pill_button(label: impl Into<String>, on_click: impl Fn() + 'static) -> View {
    let label_str = label.into();
    view()
        .h(px(44.0))
        .px(px(24.0))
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
                .text_size(px(14.5))
                .font_weight(FontWeight::BOLD),
        )
}

/// Secondary muted pill button (`Open Folder`, `Open URL`, `Load All`, `Cancel`).
pub fn secondary_pill_button(label: impl Into<String>, on_click: impl Fn() + 'static) -> View {
    let label_str = label.into();
    view()
        .h(px(44.0))
        .px(px(24.0))
        .rounded_full()
        .bg(c_rgba(0xFFFFFF, 0.15))
        .hover(|s| s.bg(c_rgba(0xFFFFFF, 0.18)))
        .active(|s| s.bg(c_rgba(0xFFFFFF, 0.24)))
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
                .text_size(px(14.5))
                .font_weight(FontWeight::BOLD),
        )
}

/// Reusable circular icon button with configurable diameter, resting tint, and icon size.
pub fn circular_icon_button(
    which: Icon,
    icon_size: f32,
    diameter: f32,
    rest_alpha: f32,
    a11y: impl Into<String>,
    on_click: impl Fn() + 'static,
) -> View {
    view()
        .w(px(diameter))
        .h(px(diameter))
        .rounded_full()
        .bg(c_rgba(0xFFFFFF, rest_alpha))
        .hover(|s| s.bg(c_rgba(0xFFFFFF, 0.18)))
        .active(|s| s.bg(c_rgba(0xFFFFFF, 0.25)))
        .flex()
        .items_center()
        .justify_center()
        .cursor_pointer()
        .role(AccessibilityRole::Button)
        .label(a11y.into())
        .on_press(move |_: &PressEvent| on_click())
        .child(icon(which, icon_size))
}

/// Reusable circular text/glyph button (e.g. `−` / `+` steppers in Preferences).
pub fn circular_glyph_button(
    glyph: &'static str,
    a11y: impl Into<String>,
    on_click: impl Fn() + 'static,
) -> View {
    view()
        .w(px(30.0))
        .h(px(30.0))
        .rounded_full()
        .bg(c_rgba(0xFFFFFF, 0.10))
        .hover(|s| s.bg(c_rgba(0xFFFFFF, 0.18)))
        .active(|s| s.bg(c_rgba(0xFFFFFF, 0.25)))
        .flex()
        .items_center()
        .justify_center()
        .cursor_pointer()
        .role(AccessibilityRole::Button)
        .label(a11y.into())
        .on_press(move |_: &PressEvent| on_click())
        .child(
            text(glyph)
                .text_size(px(14.0))
                .font_weight(FontWeight::BOLD)
                .text_color(c_rgb(TEXT_PRIMARY)),
        )
}

/// Standard `28px` circular Close button used in modal and sheet headers.
pub fn modal_close_button(state: CineState) -> View {
    circular_icon_button(Icon::Close, 13.0, 28.0, 0.10, state.t("Close"), move || {
        state.close_modal();
    })
}

/// Rounded square `32px` header action button used in bottom-sheet headers.
pub fn sheet_header_icon_button(
    which: Icon,
    label: impl Into<String>,
    active: impl IntoReactive<bool>,
    on_click: impl Fn() + 'static,
) -> View {
    let active = active.into_reactive();
    view()
        .w(px(32.0))
        .h(px(32.0))
        .rounded_lg()
        .bg(move || {
            if active.get() {
                c_rgba(0xFFFFFF, 0.20)
            } else {
                c_rgba(0xFFFFFF, 0.0)
            }
        })
        .hover(|s| s.bg(c_rgba(0xFFFFFF, 0.14)))
        .active(|s| s.bg(c_rgba(0xFFFFFF, 0.22)))
        .flex()
        .items_center()
        .justify_center()
        .cursor_pointer()
        .role(AccessibilityRole::Button)
        .label(label.into())
        .on_press(move |_: &PressEvent| on_click())
        .child(icon(which, 16.0))
}

/// Compact pill chip for contextual row actions (Playlist & Watch History).
pub fn context_action_chip(
    label: impl Into<String>,
    destructive: bool,
    on_click: impl Fn() + 'static,
) -> View {
    let label_str = label.into();
    view()
        .px(px(10.0))
        .py(px(5.0))
        .rounded_md()
        .bg(if destructive {
            c_rgba(DESTRUCTIVE, 0.20)
        } else {
            c_rgba(0xFFFFFF, 0.08)
        })
        .hover(move |s| {
            s.bg(if destructive {
                c_rgba(DESTRUCTIVE_HOVER, 0.34)
            } else {
                c_rgba(0xFFFFFF, 0.16)
            })
        })
        .cursor_pointer()
        .role(AccessibilityRole::Button)
        .label(label_str.clone())
        .on_press(move |_: &PressEvent| on_click())
        .child(
            text(label_str)
                .text_size(px(12.0))
                .font_weight(FontWeight::MEDIUM)
                .text_color(if destructive {
                    c_rgb(DESTRUCTIVE_FG)
                } else {
                    c_rgb(TEXT_PRIMARY)
                }),
        )
}

// --- Popovers & Menu Rows --------------------------------------------------------------------

/// Floating popover card container.
pub fn popover_card(width: f32) -> View {
    view()
        .w(px(width))
        .p(px(6.0))
        .rounded_xl()
        .bg(popover_bg())
        .border_1()
        .border_color(c_rgba(0xFFFFFF, 0.08))
        .shadow(drop_shadow(c_rgba(0x000000, 0.42), 12.0, 3.0))
        .flex()
        .flex_col()
        .gap(px(2.0))
        .on_press(|_: &PressEvent| {})
}

/// Flush-left action row inside popovers & context menus with optional right-aligned shortcut.
pub fn menu_action_row(
    label: impl Into<String>,
    shortcut: Option<&'static str>,
    bold: bool,
    on_click: impl Fn() + 'static,
) -> View {
    let label_str = label.into();
    let a11y = label_str.clone();
    let mut row = view()
        .w_full()
        .px(px(12.0))
        .py(px(7.0))
        .rounded_lg()
        .flex()
        .flex_row()
        .items_center()
        .justify_between()
        .gap(px(14.0))
        .cursor_pointer()
        .bg(c_rgba(0xFFFFFF, 0.0))
        .hover(|s| s.bg(c_rgba(0xFFFFFF, 0.12)))
        .active(|s| s.bg(c_rgba(0xFFFFFF, 0.18)))
        .role(AccessibilityRole::Button)
        .label(a11y)
        .on_press(move |_: &PressEvent| on_click())
        .child(
            text(label_str)
                .text_size(px(13.5))
                .font_weight(if bold {
                    FontWeight::BOLD
                } else {
                    FontWeight::NORMAL
                })
                .text_color(c_rgb(TEXT_PRIMARY))
                .truncate(),
        );

    if let Some(sc) = shortcut {
        row = row.child(
            text(sc)
                .text_size(px(12.5))
                .text_color(c_rgb(TEXT_MUTED)),
        );
    }
    row
}

/// Radio selection row inside Subtitles / Audio / Video / Chapters popovers.
pub fn menu_radio_row(
    label: impl Into<String>,
    selected: bool,
    on_click: impl Fn() + 'static,
) -> View {
    let label_str = label.into();
    let a11y = label_str.clone();
    let mut ring = view()
        .w(px(16.0))
        .h(px(16.0))
        .rounded_full()
        .border_1()
        .border_color(if selected {
            c_rgba(0xFFFFFF, 0.55)
        } else {
            c_rgba(0xFFFFFF, 0.30)
        })
        .flex()
        .items_center()
        .justify_center();

    if selected {
        ring = ring.child(
            view()
                .w(px(7.0))
                .h(px(7.0))
                .rounded_full()
                .bg(c_rgb(TEXT_PRIMARY)),
        );
    }

    view()
        .w_full()
        .px(px(10.0))
        .py(px(7.0))
        .rounded_lg()
        .flex()
        .flex_row()
        .items_center()
        .gap(px(10.0))
        .cursor_pointer()
        .bg(c_rgba(0xFFFFFF, 0.0))
        .hover(|s| s.bg(c_rgba(0xFFFFFF, 0.12)))
        .active(|s| s.bg(c_rgba(0xFFFFFF, 0.18)))
        .role(AccessibilityRole::Button)
        .label(a11y)
        .on_press(move |_: &PressEvent| on_click())
        .child(ring)
        .child(
            text(label_str)
                .flex_1()
                .text_size(px(13.5))
                .text_color(c_rgb(TEXT_PRIMARY))
                .truncate(),
        )
}

// --- Modal Shells, Headers & Cards -----------------------------------------------------------

/// Centered modal overlay backdrop; clicking outside dismisses the active modal.
pub fn modal_shell(state: CineState, card: View) -> View {
    view()
        .absolute()
        .inset_0()
        .z_index(80)
        .bg(modal_backdrop_bg())
        .flex()
        .items_center()
        .justify_center()
        .p(px(20.0))
        .on_press(move |_: &PressEvent| state.close_modal())
        .child(card.on_press(move |_: &PressEvent| {
            state.pref_dropdown.set(None);
        }))
}

/// Bottom-anchored modal sheet backdrop (`presentation-mode: bottom_sheet`).
pub fn bottom_sheet_shell(state: CineState, sheet: View) -> View {
    view()
        .absolute()
        .inset_0()
        .z_index(80)
        .bg(modal_backdrop_bg())
        .flex()
        .items_end()
        .justify_center()
        .pt(px(20.0))
        .px(px(12.0))
        .on_press(move |_: &PressEvent| state.close_modal())
        .on_mouse_up(move |_: &MouseEvent| {
            state.playlist_drag_from.set(None);
            state.playlist_drag_over.set(None);
        })
        .child(sheet.on_press(move |_: &PressEvent| {
            state.playlist_add_menu_open.set(false);
            state.playlist_row_menu.set(None);
        }))
}

/// Rounded Adwaita modal surface card.
pub fn dialog_card(width: f32, max_height: f32) -> View {
    view()
        .relative()
        .w_full()
        .max_w(px(width))
        .max_h(px(max_height))
        .rounded_2xl()
        .bg(c_rgb(BG_CANVAS))
        .border_1()
        .border_color(c_rgba(0xFFFFFF, 0.12))
        .shadow(drop_shadow(c_rgba(0x000000, 0.55), 24.0, 8.0))
        .overflow_hidden()
        .flex()
        .flex_col()
}

/// Centered Adwaita dialog header bar: balanced left slot, centered bold title, right Close button.
pub fn modal_header_with_left(
    title: impl Into<String>,
    left_slot: Option<View>,
    state: CineState,
) -> View {
    let left = view()
        .w(px(40.0))
        .flex()
        .flex_row()
        .items_center()
        .justify_start();
    let left = if let Some(el) = left_slot {
        left.child(el)
    } else {
        left
    };

    view()
        .w_full()
        .h(px(48.0))
        .px(px(12.0))
        .flex()
        .flex_row()
        .items_center()
        .justify_between()
        .child(left)
        .child(
            view()
                .flex_1()
                .flex()
                .items_center()
                .justify_center()
                .overflow_hidden()
                .child(
                    text(title.into())
                        .text_size(px(15.0))
                        .font_weight(FontWeight::BOLD)
                        .text_color(c_rgb(TEXT_PRIMARY))
                        .truncate(),
                ),
        )
        .child(
            view()
                .w(px(40.0))
                .flex()
                .flex_row()
                .items_center()
                .justify_end()
                .child(modal_close_button(state)),
        )
}

pub fn modal_header(title: impl Into<String>, state: CineState) -> View {
    modal_header_with_left(title, None, state)
}

/// Libadwaita boxed preferences/list card container.
pub fn boxed_card() -> View {
    view()
        .w_full()
        .rounded_xl()
        .bg(c_rgb(ADW_CARD_BG))
        .border_1()
        .border_color(c_rgba(0xFFFFFF, 0.06))
        .overflow_hidden()
        .flex()
        .flex_col()
}

/// Bold section heading stacked above a [`boxed_card`].
pub fn titled_card_group(heading: impl Into<String>, card: View) -> View {
    view()
        .w_full()
        .flex()
        .flex_col()
        .gap(px(6.0))
        .child(
            text(heading.into())
                .text_size(px(13.0))
                .font_weight(FontWeight::BOLD)
                .text_color(c_rgb(TEXT_PRIMARY)),
        )
        .child(card)
}

/// Centered empty/no-results placeholder with optional icon and heading.
pub fn empty_state(icon_opt: Option<(Icon, f32)>, heading: Option<String>, pad_y: f32) -> View {
    let mut box_el = view()
        .w_full()
        .py(px(pad_y))
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .gap(px(10.0));
    if let Some((ic, sz)) = icon_opt {
        box_el = box_el.child(icon(ic, sz).opacity(0.45));
    }
    if let Some(title) = heading {
        box_el = box_el.child(
            text(title)
                .text_size(px(15.5))
                .font_weight(FontWeight::BOLD)
                .text_color(c_rgb(TEXT_SECONDARY)),
        );
    }
    box_el
}

// --- Form, Search & Settings Controls --------------------------------------------------------

/// Adwaita-styled toggle switch wrapper that stops press propagation to parent rows.
pub fn adw_switch(
    a11y_label: String,
    checked: impl Fn() -> bool + Copy + 'static,
    on_toggle: impl Fn(bool) + 'static,
) -> View {
    view().on_press(|_: &PressEvent| {}).child(
        switch()
            .checked(checked)
            .accessibility_label(Some(SharedString::from(a11y_label)))
            .track_class(Some(SharedString::from(
                "w-11 h-6 p-0.5 rounded-full flex items-center cursor-pointer bg-white/20 checked:bg-[#3584e4]",
            )))
            .thumb_class(Some(SharedString::from(
                "size-5 rounded-full bg-white checked:translate-x-5",
            )))
            .on_change(move |v: &bool| on_toggle(*v)),
    )
}

/// Preferences row with title, optional muted subtitle, and right-aligned [`adw_switch`].
pub fn switch_row(
    title: impl Into<String>,
    subtitle: Option<String>,
    checked: impl Fn() -> bool + Copy + 'static,
    on_toggle: impl Fn(bool) + Copy + 'static,
) -> View {
    let title_str = title.into();
    let mut left = view()
        .flex_1()
        .flex()
        .flex_col()
        .gap(px(2.0))
        .child(
            text(title_str.clone())
                .text_size(px(14.0))
                .font_weight(FontWeight::NORMAL)
                .text_color(c_rgb(TEXT_PRIMARY)),
        );
    if let Some(sub) = subtitle {
        left = left.child(
            text(sub)
                .text_size(px(11.5))
                .text_color(c_rgb(TEXT_MUTED)),
        );
    }

    view()
        .w_full()
        .min_h(px(52.0))
        .px(px(14.0))
        .py(px(10.0))
        .hover(|s| s.bg(c_rgba(0xFFFFFF, 0.04)))
        .flex()
        .flex_row()
        .items_center()
        .justify_between()
        .gap(px(12.0))
        .cursor_pointer()
        .on_press(move |_: &PressEvent| on_toggle(!checked()))
        .child(left)
        .child(adw_switch(title_str, checked, on_toggle))
}

/// Generic expandable inline dropdown row inside a [`boxed_card`] (e.g. Mouse Click Actions).
pub fn dropdown_select_row<T: Copy + PartialEq + 'static>(
    state: CineState,
    dropdown_id: &'static str,
    title: String,
    options: &'static [T],
    label_of: fn(T) -> &'static str,
    current: impl Fn() -> T + Copy + 'static,
    on_select: impl Fn(T) + Copy + 'static,
) -> View {
    view()
        .w_full()
        .flex()
        .flex_col()
        .child(
            view()
                .w_full()
                .min_h(px(52.0))
                .px(px(14.0))
                .py(px(10.0))
                .hover(|s| s.bg(c_rgba(0xFFFFFF, 0.05)))
                .flex()
                .flex_row()
                .items_center()
                .justify_between()
                .cursor_pointer()
                .role(AccessibilityRole::Button)
                .label(title.clone())
                .on_press(move |_: &PressEvent| {
                    state.pref_dropdown.update(|cur| {
                        *cur = if *cur == Some(dropdown_id) {
                            None
                        } else {
                            Some(dropdown_id)
                        };
                    });
                })
                .child(
                    text(title)
                        .text_size(px(14.0))
                        .text_color(c_rgb(TEXT_PRIMARY)),
                )
                .child(
                    view()
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap(px(6.0))
                        .child(
                            text(move || state.t(label_of(current())))
                                .text_size(px(13.5))
                                .text_color(c_rgb(TEXT_SECONDARY)),
                        )
                        .child(icon(Icon::ChevronDown, 14.0)),
                ),
        )
        .child(when(
            move || state.pref_dropdown.get() == Some(dropdown_id),
            move || {
                let cur = current();
                let mut list = view()
                    .w_full()
                    .px(px(10.0))
                    .pb(px(8.0))
                    .flex()
                    .flex_col()
                    .gap(px(2.0))
                    .on_press(|_: &PressEvent| {});
                for &opt in options {
                    let is_sel = cur == opt;
                    list = list.child(
                        view()
                            .w_full()
                            .px(px(12.0))
                            .py(px(7.0))
                            .rounded_lg()
                            .bg(if is_sel {
                                c_rgba(ACCENT, 0.25)
                            } else {
                                c_rgba(0xFFFFFF, 0.04)
                            })
                            .hover(|s| s.bg(c_rgba(0xFFFFFF, 0.12)))
                            .cursor_pointer()
                            .on_press(move |_: &PressEvent| {
                                on_select(opt);
                                state.pref_dropdown.set(None);
                            })
                            .child(
                                text(state.t(label_of(opt)))
                                    .text_size(px(13.0))
                                    .font_weight(if is_sel {
                                        FontWeight::SEMIBOLD
                                    } else {
                                        FontWeight::NORMAL
                                    })
                                    .text_color(c_rgb(TEXT_PRIMARY)),
                            ),
                    );
                }
                list
            },
        ))
}

/// Reusable rounded search bar with magnifying-glass icon and optional clear button.
pub fn search_input_box(
    value: Signal<String>,
    label: impl Into<String>,
    placeholder: impl Into<String>,
    clear_label: Option<String>,
    max_width: f32,
    border_alpha: f32,
) -> View {
    let mut box_el = view()
        .w_full()
        .max_w(px(max_width))
        .h(px(34.0))
        .px(px(10.0))
        .rounded_lg()
        .bg(c_rgb(ADW_CARD_BG))
        .border_1()
        .border_color(c_rgba(0xFFFFFF, border_alpha))
        .flex()
        .flex_row()
        .items_center()
        .gap(px(8.0))
        .child(icon(Icon::Search, 14.0).opacity(0.65))
        .child(
            input()
                .flex_1()
                .h(px(30.0))
                .bg(c_rgba(0x000000, 0.0))
                .text_color(c_rgb(TEXT_PRIMARY))
                .text_size(px(13.0))
                .label(label.into())
                .placeholder(placeholder.into())
                .placeholder_color(c_rgb(TEXT_MUTED))
                .value(value)
                .on_change(move |q: &str| {
                    value.set(q.to_owned());
                }),
        );

    if let Some(clear_a11y) = clear_label {
        box_el = box_el.child(when(
            move || !value.get().is_empty(),
            move || {
                view()
                    .w(px(22.0))
                    .h(px(22.0))
                    .rounded_full()
                    .hover(|s| s.bg(c_rgba(0xFFFFFF, 0.14)))
                    .flex()
                    .items_center()
                    .justify_center()
                    .cursor_pointer()
                    .role(AccessibilityRole::Button)
                    .label(clear_a11y.clone())
                    .on_press(move |_: &PressEvent| {
                        value.set(String::new());
                    })
                    .child(icon(Icon::Close, 11.0))
            },
        ));
    }

    box_el
}
