//! Video Options popover powered by `nsh-longbridge` `Button`, `Toggle`, and `Select`.

use nsh_core::prelude::*;
use nsh_longbridge::{
    ButtonElement, ButtonVariant, SelectItem, SelectValue, Size, button as lb_button,
    select as lb_select, toggle as lb_toggle,
};

use crate::{
    config::ASPECT_LABELS,
    state::CineState,
    ui::{
        icons::{Icon, icon},
        theme::{ACCENT, TEXT_MUTED, TEXT_PRIMARY, c_rgb, c_rgba},
    },
};

pub fn options_panel(state: CineState) -> View {
    view()
        .w_full()
        .h(move || px((window().height.0 - 110.0).clamp(220.0, 492.0)))
        .p(px(10.0))
        .flex()
        .flex_col()
        .gap(px(5.0))
        // Top full-width Reset All button
        .child(
            lb_button()
                .variant(ButtonVariant::Secondary)
                .size(Size::Sm)
                .accessibility_label(Some(SharedString::from(state.t("Reset All"))))
                .w_full()
                .h(px(30.0))
                .rounded_lg()
                .bg(c_rgba(0xFFFFFF, 0.10))
                .hover(|s| s.bg(c_rgba(0xFFFFFF, 0.16)))
                .active(|s| s.bg(c_rgba(0xFFFFFF, 0.24)))
                .on_press(move |_: &_| {
                    state.reset_all_options();
                })
                .child(
                    text(move || state.t("Reset All"))
                        .text_size(px(13.5))
                        .font_weight(FontWeight::BOLD)
                        .text_color(c_rgb(TEXT_PRIMARY)),
                ),
        )
        .child(
            scroll().flex_1().child(
                view()
                    .w_full()
                    .flex()
                    .flex_col()
                    .gap(px(4.5))
                    .pb(px(2.0))
                    // Aspect Ratio select
                    .child(select_row(
                        state,
                        "Aspect Ratio",
                        "Reset Aspect Ratio",
                        "Select Aspect Ratio",
                        move || state.options.get().aspect_idx != 0,
                        move || state.options.get().aspect_idx,
                        move || false,
                        move || state.set_aspect_idx(0),
                        move |idx| state.set_aspect_idx(idx),
                    ))
                    // Crop select
                    .child(select_row(
                        state,
                        "Crop",
                        "Reset Crop",
                        "Select Crop",
                        move || {
                            let o = state.options.get();
                            o.crop_idx != 0 || o.custom_crop
                        },
                        move || state.options.get().crop_idx,
                        move || {
                            let o = state.options.get();
                            o.crop_idx == 0 && o.custom_crop
                        },
                        move || state.set_crop_idx(0),
                        move |idx| state.set_crop_idx(idx),
                    ))
                    // Rotate
                    .child(action_pair_row(
                        state,
                        "Rotate",
                        "Reset Rotation",
                        move || {
                            let r = state.options.get().rotate;
                            if r != 0 {
                                Some(format!("{r}°"))
                            } else {
                                None
                            }
                        },
                        move || state.options.get().rotate != 0,
                        move || state.reset_rotate(),
                        Icon::RotateLeft,
                        "Rotate Left",
                        move || false,
                        move || state.rotate_by(-90),
                        Icon::RotateRight,
                        "Rotate Right",
                        move || false,
                        move || state.rotate_by(90),
                    ))
                    // Flip
                    .child(action_pair_row(
                        state,
                        "Flip",
                        "Reset Flip",
                        || None,
                        move || {
                            let o = state.options.get();
                            o.flip_h || o.flip_v
                        },
                        move || state.reset_flip(),
                        Icon::FlipH,
                        "Flip Horizontally",
                        move || state.options.get().flip_h,
                        move || state.toggle_flip_h(),
                        Icon::FlipV,
                        "Flip Vertically",
                        move || state.options.get().flip_v,
                        move || state.toggle_flip_v(),
                    ))
                    // Zoom (-3.00 .. 3.00, step 0.05)
                    .child(stepper_row(
                        state,
                        "Zoom",
                        "Reset Zoom",
                        "Decrease Zoom",
                        "Increase Zoom",
                        move || state.options.get().zoom.abs() > 0.001,
                        move || format!("{:.2}", state.options.get().zoom),
                        move || state.set_zoom(0.0),
                        move || state.set_zoom(state.options.get_untracked().zoom - 0.05),
                        move || state.set_zoom(state.options.get_untracked().zoom + 0.05),
                    ))
                    // Contrast (-100 .. 100, step 1)
                    .child(stepper_row(
                        state,
                        "Contrast",
                        "Reset Contrast",
                        "Decrease Contrast",
                        "Increase Contrast",
                        move || state.options.get().contrast != 0,
                        move || format!("{}", state.options.get().contrast),
                        move || state.set_eq("contrast", 0),
                        move || {
                            state.set_eq("contrast", state.options.get_untracked().contrast - 1)
                        },
                        move || {
                            state.set_eq("contrast", state.options.get_untracked().contrast + 1)
                        },
                    ))
                    // Brightness (-100 .. 100, step 1)
                    .child(stepper_row(
                        state,
                        "Brightness",
                        "Reset Brightness",
                        "Decrease Brightness",
                        "Increase Brightness",
                        move || state.options.get().brightness != 0,
                        move || format!("{}", state.options.get().brightness),
                        move || state.set_eq("brightness", 0),
                        move || {
                            state.set_eq(
                                "brightness",
                                state.options.get_untracked().brightness - 1,
                            )
                        },
                        move || {
                            state.set_eq(
                                "brightness",
                                state.options.get_untracked().brightness + 1,
                            )
                        },
                    ))
                    // Gamma (-100 .. 100, step 1)
                    .child(stepper_row(
                        state,
                        "Gamma",
                        "Reset Gamma",
                        "Decrease Gamma",
                        "Increase Gamma",
                        move || state.options.get().gamma != 0,
                        move || format!("{}", state.options.get().gamma),
                        move || state.set_eq("gamma", 0),
                        move || state.set_eq("gamma", state.options.get_untracked().gamma - 1),
                        move || state.set_eq("gamma", state.options.get_untracked().gamma + 1),
                    ))
                    // Saturation (-100 .. 100, step 1)
                    .child(stepper_row(
                        state,
                        "Saturation",
                        "Reset Saturation",
                        "Decrease Saturation",
                        "Increase Saturation",
                        move || state.options.get().saturation != 0,
                        move || format!("{}", state.options.get().saturation),
                        move || state.set_eq("saturation", 0),
                        move || {
                            state.set_eq(
                                "saturation",
                                state.options.get_untracked().saturation - 1,
                            )
                        },
                        move || {
                            state.set_eq(
                                "saturation",
                                state.options.get_untracked().saturation + 1,
                            )
                        },
                    ))
                    // Hue (-100 .. 100, step 1)
                    .child(stepper_row(
                        state,
                        "Hue",
                        "Reset Hue",
                        "Decrease Hue",
                        "Increase Hue",
                        move || state.options.get().hue != 0,
                        move || format!("{}", state.options.get().hue),
                        move || state.set_eq("hue", 0),
                        move || state.set_eq("hue", state.options.get_untracked().hue - 1),
                        move || state.set_eq("hue", state.options.get_untracked().hue + 1),
                    ))
                    // Subtitle Delay (-999.9 .. 999.9, step 0.1)
                    .child(stepper_row(
                        state,
                        "Subtitle Delay",
                        "Reset Subtitle Delay",
                        "Decrease Subtitle Delay",
                        "Increase Subtitle Delay",
                        move || state.options.get().sub_delay.abs() > 0.001,
                        move || format!("{:.1}", state.options.get().sub_delay),
                        move || state.set_sub_delay(0.0),
                        move || state.set_sub_delay(state.options.get_untracked().sub_delay - 0.1),
                        move || state.set_sub_delay(state.options.get_untracked().sub_delay + 0.1),
                    ))
                    // Audio Delay (-999.9 .. 999.9, step 0.1)
                    .child(stepper_row(
                        state,
                        "Audio Delay",
                        "Reset Audio Delay",
                        "Decrease Audio Delay",
                        "Increase Audio Delay",
                        move || state.options.get().audio_delay.abs() > 0.001,
                        move || format!("{:.1}", state.options.get().audio_delay),
                        move || state.set_audio_delay(0.0),
                        move || {
                            state.set_audio_delay(state.options.get_untracked().audio_delay - 0.1)
                        },
                        move || {
                            state.set_audio_delay(state.options.get_untracked().audio_delay + 0.1)
                        },
                    ))
                    // Playback Speed (0.25 .. 10.00, step 0.25)
                    .child(stepper_row(
                        state,
                        "Playback Speed",
                        "Reset Playback Speed",
                        "Decrease Playback Speed",
                        "Increase Playback Speed",
                        move || (state.speed.get() - 1.0).abs() > 0.001,
                        move || format!("{:.2}", state.speed.get()),
                        move || state.set_speed(1.0),
                        move || state.set_speed(state.speed.get_untracked() - 0.25),
                        move || state.set_speed(state.speed.get_untracked() + 0.25),
                    )),
            ),
        )
}

fn reset_btn(
    a11y_label: impl Into<String>,
    dirty: impl Fn() -> bool + Copy + 'static,
    on_reset: impl Fn() + 'static,
) -> ButtonElement {
    lb_button()
        .variant(ButtonVariant::Ghost)
        .icon_only(true)
        .disabled(move || !dirty())
        .accessibility_label(Some(SharedString::from(a11y_label.into())))
        .w(px(26.0))
        .h(px(26.0))
        .rounded_lg()
        .hover(|s| s.bg(c_rgba(0xFFFFFF, 0.14)))
        .on_press(move |_: &_| on_reset())
        .child(icon(Icon::Undo, 14.0))
}

/// Exact `50px` wide button so `50 + 8 + 50 = 108px` aligns seamlessly with the `108px` selects
/// and Rotate/Flip pairs.
fn spin_step_btn(
    which: Icon,
    a11y_label: impl Into<String>,
    on_click: impl Fn() + 'static,
) -> ButtonElement {
    lb_button()
        .variant(ButtonVariant::Secondary)
        .icon_only(true)
        .accessibility_label(Some(SharedString::from(a11y_label.into())))
        .w(px(50.0))
        .h(px(27.0))
        .rounded_lg()
        .bg(c_rgba(0xFFFFFF, 0.10))
        .hover(|s| s.bg(c_rgba(0xFFFFFF, 0.16)))
        .active(|s| s.bg(c_rgba(0xFFFFFF, 0.24)))
        .on_press(move |_: &_| on_click())
        .child(icon(which, 14.0))
}

#[allow(clippy::too_many_arguments)]
fn select_row(
    state: CineState,
    label: &'static str,
    reset_label: &'static str,
    trigger_label: &'static str,
    dirty: impl Fn() -> bool + Copy + 'static,
    selected_idx: impl Fn() -> usize + Copy + 'static,
    is_custom: impl Fn() -> bool + Copy + 'static,
    on_reset: impl Fn() + 'static,
    on_select: impl Fn(usize) + Copy + 'static,
) -> View {
    let items_fn = move || {
        ASPECT_LABELS
            .iter()
            .enumerate()
            .map(|(i, preset)| {
                let title = if i == 0 {
                    if is_custom() {
                        state.t("Custom")
                    } else {
                        state.t("Original")
                    }
                } else {
                    (*preset).to_owned()
                };
                SelectItem::new(i.to_string(), title)
            })
            .collect::<Vec<_>>()
    };

    view()
        .w_full()
        .flex()
        .flex_row()
        .items_center()
        .justify_between()
        .gap(px(8.0))
        .child(
            view()
                .flex()
                .flex_row()
                .items_center()
                .gap(px(6.0))
                .child(reset_btn(state.t(reset_label), dirty, on_reset))
                .child(
                    text(move || state.t(label))
                        .text_size(px(13.5))
                        .font_weight(FontWeight::BOLD)
                        .text_color(c_rgb(TEXT_PRIMARY)),
                ),
        )
        .child(
            lb_select()
                .size(Size::Xs)
                .w(px(108.0))
                .accessibility_label(Some(SharedString::from(state.t(trigger_label))))
                .items(items_fn)
                .value(move || {
                    SelectValue::Controlled(Some(SharedString::from(selected_idx().to_string())))
                })
                .on_change(move |val: &Option<SharedString>| {
                    if let Some(s) = val
                        && let Ok(idx) = s.parse::<usize>()
                    {
                        on_select(idx);
                    }
                }),
        )
}

#[allow(clippy::too_many_arguments)]
fn stepper_row(
    state: CineState,
    label: &'static str,
    reset_label: &'static str,
    dec_label: &'static str,
    inc_label: &'static str,
    dirty: impl Fn() -> bool + Copy + 'static,
    value_text: impl Fn() -> String + 'static,
    on_reset: impl Fn() + 'static,
    on_dec: impl Fn() + 'static,
    on_inc: impl Fn() + 'static,
) -> View {
    view()
        .w_full()
        .flex()
        .flex_row()
        .items_center()
        .justify_between()
        .gap(px(6.0))
        .child(
            view()
                .flex()
                .flex_row()
                .items_center()
                .gap(px(6.0))
                .child(reset_btn(state.t(reset_label), dirty, on_reset))
                .child(
                    text(move || state.t(label))
                        .text_size(px(13.5))
                        .font_weight(FontWeight::BOLD)
                        .text_color(c_rgb(TEXT_PRIMARY)),
                ),
        )
        .child(
            view()
                .flex()
                .flex_row()
                .items_center()
                .gap(px(8.0))
                .child(
                    view()
                        .min_w(px(42.0))
                        .flex()
                        .flex_row()
                        .items_center()
                        .justify_end()
                        .child(
                            text(value_text)
                                .text_size(px(13.5))
                                .font_weight(FontWeight::BOLD)
                                .text_color(c_rgb(TEXT_PRIMARY)),
                        ),
                )
                .child(spin_step_btn(Icon::Minus, state.t(dec_label), on_dec))
                .child(spin_step_btn(Icon::Plus, state.t(inc_label), on_inc)),
        )
}

#[allow(clippy::too_many_arguments)]
fn action_pair_row(
    state: CineState,
    label: &'static str,
    reset_label: &'static str,
    badge: impl Fn() -> Option<String> + 'static,
    dirty: impl Fn() -> bool + Copy + 'static,
    on_reset: impl Fn() + 'static,
    left_icon: Icon,
    left_label: &'static str,
    left_active: impl Fn() -> bool + Copy + 'static,
    on_left: impl Fn() + 'static,
    right_icon: Icon,
    right_label: &'static str,
    right_active: impl Fn() -> bool + Copy + 'static,
    on_right: impl Fn() + 'static,
) -> View {
    view()
        .w_full()
        .flex()
        .flex_row()
        .items_center()
        .justify_between()
        .gap(px(8.0))
        .child(
            view()
                .flex()
                .flex_row()
                .items_center()
                .gap(px(6.0))
                .child(reset_btn(state.t(reset_label), dirty, on_reset))
                .child(
                    text(move || state.t(label))
                        .text_size(px(13.5))
                        .font_weight(FontWeight::BOLD)
                        .text_color(c_rgb(TEXT_PRIMARY)),
                )
                .child(
                    text(move || badge().unwrap_or_default())
                        .text_size(px(11.5))
                        .text_color(c_rgb(TEXT_MUTED)),
                ),
        )
        .child(
            view()
                .flex()
                .flex_row()
                .items_center()
                .gap(px(8.0))
                .child(
                    lb_toggle()
                        .pressed(left_active)
                        .accessibility_label(Some(SharedString::from(state.t(left_label))))
                        .w(px(50.0))
                        .h(px(27.0))
                        .rounded_lg()
                        .bg(move || {
                            if left_active() {
                                c_rgba(ACCENT, 0.35)
                            } else {
                                c_rgba(0xFFFFFF, 0.10)
                            }
                        })
                        .hover(|s| s.bg(c_rgba(0xFFFFFF, 0.16)))
                        .active(|s| s.bg(c_rgba(0xFFFFFF, 0.24)))
                        .on_change(move |_: &bool| on_left())
                        .child(icon(left_icon, 15.0)),
                )
                .child(
                    lb_toggle()
                        .pressed(right_active)
                        .accessibility_label(Some(SharedString::from(state.t(right_label))))
                        .w(px(50.0))
                        .h(px(27.0))
                        .rounded_lg()
                        .bg(move || {
                            if right_active() {
                                c_rgba(ACCENT, 0.35)
                            } else {
                                c_rgba(0xFFFFFF, 0.10)
                            }
                        })
                        .hover(|s| s.bg(c_rgba(0xFFFFFF, 0.16)))
                        .active(|s| s.bg(c_rgba(0xFFFFFF, 0.24)))
                        .on_change(move |_: &bool| on_right())
                        .child(icon(right_icon, 15.0)),
                ),
        )
}
