//! Reusable UI compositions built over `nsh-longbridge` styled controls and Cine NSH theme tokens.

use nsh_core::prelude::*;
use nsh_longbridge::{
    ButtonElement, ButtonVariant, EmptyMediaVariant, IconName, InputGroupAlign, SelectItem,
    SelectValue, Size, ToggleElement, ToggleVariant, button as lb_button, empty, empty_header,
    empty_media, empty_title, input as lb_input, input_group, input_group_addon,
    input_group_button, select as lb_select, switch as lb_switch, toggle as lb_toggle,
    tooltip as lb_tooltip,
};

use crate::{
    state::CineState,
    ui::{
        icons::{Icon, icon},
        theme::{
            ACCENT, ACCENT_STANDALONE, ADW_CARD_BG, BG_CANVAS, CINE_LIGHT_PILL,
            CINE_LIGHT_PILL_FG, CINE_LIGHT_PILL_HOVER, TEXT_PRIMARY, c_rgb, c_rgba, drop_shadow,
            popover_bg,
        },
    },
};

// --- Buttons (`nsh-longbridge::Button` & `Toggle`) -------------------------------------------

/// Circular translucent icon button used across the OSD playback bar & header.
pub fn osd_icon_button(
    icon_el: impl IntoElement,
    label: impl Into<String>,
    active: impl IntoReactive<bool>,
    on_click: impl Fn() + 'static,
) -> ButtonElement {
    let label_str = label.into();
    let tip_text = label_str.clone();
    let active = active.into_reactive();
    let active_bg = active.clone();
    lb_button()
        .variant(ButtonVariant::Ghost)
        .icon_only(true)
        .selected(move || active.get())
        .accessibility_label(Some(SharedString::from(label_str)))
        .w(px(34.0))
        .h(px(34.0))
        .rounded_full()
        .bg(move || {
            if active_bg.get() {
                c_rgba(0xFFFFFF, 0.20)
            } else {
                c_rgba(0xFFFFFF, 0.0)
            }
        })
        .hover(|s| s.bg(c_rgba(0xFFFFFF, 0.20)))
        .active(|s| s.bg(c_rgba(0xFFFFFF, 0.30)))
        .tooltip(lb_tooltip().child(tip_text))
        .on_press(move |_: &_| on_click())
        .child(icon_el)
}

/// OSD toggle button (`shuffle`, `loop`, `ab-loop`) backed by `nsh-longbridge::Toggle`:
/// - `checked`: frosted translucent circle with subtle `1px` white rim
/// - `accent_a_loop`: accent blue tint & border when only A-point is set
pub fn osd_toggle_button(
    icon_el: impl IntoElement,
    label: impl Into<String>,
    checked: impl IntoReactive<bool>,
    accent_a_loop: impl IntoReactive<bool>,
    on_click: impl Fn() + 'static,
) -> ToggleElement {
    let label_str = label.into();
    let tip_text = label_str.clone();
    let checked_state = checked.into_reactive();
    let checked_bg = checked_state.clone();
    let checked_bd = checked_state.clone();
    let accent_bg = accent_a_loop.into_reactive();
    let accent_bd = accent_bg.clone();
    lb_toggle()
        .variant(ToggleVariant::Default)
        .pressed(move || checked_state.get())
        .accessibility_label(Some(SharedString::from(label_str)))
        .w(px(34.0))
        .h(px(34.0))
        .rounded_full()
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
        .tooltip(lb_tooltip().child(tip_text))
        .on_change(move |_: &bool| on_click())
        .child(icon_el)
}

/// Primary pill button (`suggested-action` style, `44px` height).
pub fn primary_pill_button(label: impl Into<String>, on_click: impl Fn() + 'static) -> ButtonElement {
    let label_str = label.into();
    lb_button()
        .variant(ButtonVariant::Default)
        .size(Size::Lg)
        .accessibility_label(Some(SharedString::from(label_str.clone())))
        .h(px(44.0))
        .px(px(24.0))
        .rounded_full()
        .bg(c_rgb(CINE_LIGHT_PILL))
        .hover(|s| s.bg(c_rgb(CINE_LIGHT_PILL_HOVER)))
        .active(|s| s.bg(c_rgb(0xCCCCCC)))
        .on_press(move |_: &_| on_click())
        .child(
            text(label_str)
                .text_color(c_rgb(CINE_LIGHT_PILL_FG))
                .text_size(px(14.5))
                .font_weight(FontWeight::BOLD),
        )
}

/// Secondary muted pill button (`Open Folder`, `Open URL`, `Cancel`).
pub fn secondary_pill_button(
    label: impl Into<String>,
    on_click: impl Fn() + 'static,
) -> ButtonElement {
    let label_str = label.into();
    lb_button()
        .variant(ButtonVariant::Secondary)
        .size(Size::Lg)
        .accessibility_label(Some(SharedString::from(label_str.clone())))
        .h(px(44.0))
        .px(px(24.0))
        .rounded_full()
        .bg(c_rgba(0xFFFFFF, 0.15))
        .hover(|s| s.bg(c_rgba(0xFFFFFF, 0.18)))
        .active(|s| s.bg(c_rgba(0xFFFFFF, 0.24)))
        .on_press(move |_: &_| on_click())
        .child(
            text(label_str)
                .text_color(c_rgb(TEXT_PRIMARY))
                .text_size(px(14.5))
                .font_weight(FontWeight::BOLD),
        )
}

/// Reusable circular icon button backed by `nsh-longbridge::Button`.
pub fn circular_icon_button(
    which: Icon,
    icon_size: f32,
    diameter: f32,
    rest_alpha: f32,
    a11y: impl Into<String>,
    on_click: impl Fn() + 'static,
) -> ButtonElement {
    let label_str = a11y.into();
    lb_button()
        .variant(ButtonVariant::Ghost)
        .icon_only(true)
        .accessibility_label(Some(SharedString::from(label_str)))
        .w(px(diameter))
        .h(px(diameter))
        .rounded_full()
        .bg(c_rgba(0xFFFFFF, rest_alpha))
        .hover(|s| s.bg(c_rgba(0xFFFFFF, 0.18)))
        .active(|s| s.bg(c_rgba(0xFFFFFF, 0.25)))
        .on_press(move |_: &_| on_click())
        .child(icon(which, icon_size))
}

/// Reusable circular icon stepper button (minus / plus steppers).
pub fn circular_glyph_button(
    which: Icon,
    a11y: impl Into<String>,
    on_click: impl Fn() + 'static,
) -> ButtonElement {
    circular_icon_button(which, 14.0, 30.0, 0.10, a11y, on_click)
}

/// Standard `28px` circular Close button used in modal and sheet headers.
pub fn modal_close_button(state: CineState) -> ButtonElement {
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
) -> ButtonElement {
    let label_str = label.into();
    let tip = label_str.clone();
    let active = active.into_reactive();
    let active_bg = active.clone();
    lb_button()
        .variant(ButtonVariant::Ghost)
        .icon_only(true)
        .selected(move || active.get())
        .accessibility_label(Some(SharedString::from(label_str)))
        .w(px(32.0))
        .h(px(32.0))
        .rounded_lg()
        .bg(move || {
            if active_bg.get() {
                c_rgba(0xFFFFFF, 0.20)
            } else {
                c_rgba(0xFFFFFF, 0.0)
            }
        })
        .hover(|s| s.bg(c_rgba(0xFFFFFF, 0.14)))
        .active(|s| s.bg(c_rgba(0xFFFFFF, 0.22)))
        .tooltip(lb_tooltip().child(tip))
        .on_press(move |_: &_| on_click())
        .child(icon(which, 16.0))
}

/// Compact pill chip for contextual row actions (Playlist & Watch History).
pub fn context_action_chip(
    label: impl Into<String>,
    destructive: bool,
    on_click: impl Fn() + 'static,
) -> ButtonElement {
    let label_str = label.into();
    lb_button()
        .variant(if destructive {
            ButtonVariant::Destructive
        } else {
            ButtonVariant::Secondary
        })
        .size(Size::Xs)
        .accessibility_label(Some(SharedString::from(label_str.clone())))
        .on_press(move |_: &_| on_click())
        .child(label_str)
}

// --- Popovers & Menu Cards -------------------------------------------------------------------

/// Floating popover card container (used by custom content popovers).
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

// --- Modal Cards, Headers & Grouped Sections -------------------------------------------------

/// Rounded Adwaita modal surface container used inside `nsh-longbridge::DialogContent`.
pub fn dialog_card(width: f32, max_height: f32) -> View {
    view()
        .relative()
        .w_full()
        .max_w(px(width))
        .max_h(px(max_height))
        .rounded_2xl()
        .bg(c_rgb(BG_CANVAS))
        .overflow_hidden()
        .flex()
        .flex_col()
}

/// Centered Adwaita dialog header bar: balanced left slot, centered bold title, right Close button.
pub fn modal_header_with_left(
    title: impl Into<String>,
    left_slot: Option<AnyElement>,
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
                        .role(AccessibilityRole::Header)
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
                .text_color(c_rgb(TEXT_PRIMARY))
                .role(AccessibilityRole::Header),
        )
        .child(card)
}

/// Centered empty/no-results placeholder backed by `nsh-longbridge::Empty`.
pub fn empty_state(icon_opt: Option<(Icon, f32)>, heading: Option<String>, pad_y: f32) -> View {
    let mut header = empty_header();
    if let Some((ic, sz)) = icon_opt {
        header = header.child(
            empty_media()
                .variant(EmptyMediaVariant::Default)
                .child(icon(ic, sz).opacity(0.45)),
        );
    }
    if let Some(title) = heading {
        header = header.child(empty_title().child(title));
    }
    view()
        .w_full()
        .py(px(pad_y))
        .flex()
        .items_center()
        .justify_center()
        .child(empty().child(header))
}

// --- Form, Search & Settings Controls --------------------------------------------------------

/// `nsh-longbridge::Switch` wrapper that stops press propagation to parent rows.
pub fn adw_switch(
    a11y_label: String,
    checked: impl Fn() -> bool + Copy + 'static,
    on_toggle: impl Fn(bool) + 'static,
) -> View {
    view().on_press(|_: &PressEvent| {}).child(
        lb_switch()
            .checked(checked)
            .accessibility_label(Some(SharedString::from(a11y_label)))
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
                .text_color(c_rgba(0xA8A8AE, 0.85)),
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

/// Generic semantic dropdown row backed by `nsh-longbridge::Select` inside a [`boxed_card`].
pub fn dropdown_select_row<T: Copy + PartialEq + 'static>(
    state: CineState,
    _dropdown_id: &'static str,
    title: String,
    options: &'static [T],
    label_of: fn(T) -> &'static str,
    current: impl Fn() -> T + Copy + 'static,
    on_select: impl Fn(T) + Copy + 'static,
) -> View {
    let items_fn = move || {
        options
            .iter()
            .enumerate()
            .map(|(i, opt)| SelectItem::new(i.to_string(), state.t(label_of(*opt))))
            .collect::<Vec<_>>()
    };
    let val_fn = move || {
        let cur = current();
        let idx = options.iter().position(|&o| o == cur).unwrap_or(0);
        SelectValue::Controlled(Some(SharedString::from(idx.to_string())))
    };

    view()
        .w_full()
        .min_h(px(52.0))
        .px(px(14.0))
        .py(px(10.0))
        .flex()
        .flex_row()
        .items_center()
        .justify_between()
        .gap(px(12.0))
        .child(
            text(title.clone())
                .text_size(px(14.0))
                .text_color(c_rgb(TEXT_PRIMARY)),
        )
        .child(
            lb_select()
                .size(Size::Sm)
                .w(px(176.0))
                .accessibility_label(Some(SharedString::from(title)))
                .items(items_fn)
                .value(val_fn)
                .on_change(move |v: &Option<SharedString>| {
                    if let Some(s) = v
                        && let Ok(idx) = s.parse::<usize>()
                        && let Some(&opt) = options.get(idx)
                    {
                        on_select(opt);
                    }
                }),
        )
}

/// Reusable rounded search bar powered by `nsh-longbridge::InputGroup` + `Input`.
pub fn search_input_box(
    value: Signal<String>,
    label: impl Into<String>,
    placeholder: impl Into<String>,
    clear_label: Option<String>,
    max_width: f32,
    _border_alpha: f32,
) -> View {
    let mut group = input_group()
        .size(Size::Sm)
        .w_full()
        .child(input_group_addon().child(icon(Icon::Search, 14.0).opacity(0.65)))
        .child(
            lb_input()
                .accessibility_label(Some(SharedString::from(label.into())))
                .placeholder(Some(SharedString::from(placeholder.into())))
                .value(move || Some(SharedString::from(value.get())))
                .on_change(move |q: &String| {
                    value.set(q.clone());
                }),
        );

    if let Some(clear_a11y) = clear_label {
        group = group.child(when(
            move || !value.get().is_empty(),
            move || {
                input_group_addon()
                    .align(InputGroupAlign::InlineEnd)
                    .child(
                        input_group_button()
                            .variant(ButtonVariant::Ghost)
                            .icon_only(true)
                            .icon(Some(IconName::X))
                            .accessibility_label(Some(SharedString::from(clear_a11y.clone())))
                            .on_press(move |_: &_| {
                                value.set(String::new());
                            }),
                    )
            },
        ));
    }

    view().w_full().max_w(px(max_width)).child(group)
}
