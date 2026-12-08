//! Video Options popover matching Cine's `options.blp` & `options.py`.
//!
//! Controls: Reset All, Aspect Ratio, Crop, Rotate, Flip H/V, Zoom, Contrast,
//! Brightness, Gamma, Saturation, Hue, Subtitle Delay, Audio Delay, Playback Speed.

use nsh_core::prelude::*;

use crate::{
    config::ASPECT_LABELS,
    state::CineState,
    ui::{
        icons::{Icon, icon},
        theme::{
            ACCENT, TEXT_MUTED, TEXT_PRIMARY, TEXT_SECONDARY, c_rgb, c_rgba, popover_bg,
            separator_line,
        },
    },
};

pub fn options_panel(state: CineState) -> View {
    view()
        .w(px(330.0))
        .max_h(px(480.0))
        .p(px(12.0))
        .rounded_xl()
        .bg(popover_bg())
        .border_1()
        .border_color(c_rgba(0xFFFFFF, 0.14))
        .flex()
        .flex_col()
        .gap(px(8.0))
        .on_press(|_: &PressEvent| {})
        .child(
            view()
                .w_full()
                .py(px(8.0))
                .rounded_lg()
                .bg(c_rgba(0xFFFFFF, 0.09))
                .hover(|s| s.bg(c_rgba(0xFFFFFF, 0.16)))
                .flex()
                .items_center()
                .justify_center()
                .cursor_pointer()
                .role(AccessibilityRole::Button)
                .label("Reset All")
                .on_press(move |_: &PressEvent| state.reset_all_options())
                .child(
                    text("Reset All")
                        .text_size(px(13.0))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(c_rgb(TEXT_PRIMARY)),
                ),
        )
        .child(separator_line())
        .child(
            scroll()
                .flex_1()
                .child(
                    view()
                        .w_full()
                        .flex()
                        .flex_col()
                        .gap(px(8.0))
                        .pb(px(4.0))
                        // Aspect Ratio
                        .child(cycle_row(
                            "Aspect Ratio",
                            move || state.options.get().aspect_idx != 0,
                            move || ASPECT_LABELS[state.options.get().aspect_idx].to_owned(),
                            move || state.set_aspect_idx(0),
                            move || {
                                let cur = state.options.get_untracked().aspect_idx;
                                let next = if cur == 0 {
                                    ASPECT_LABELS.len() - 1
                                } else {
                                    cur - 1
                                };
                                state.set_aspect_idx(next);
                            },
                            move || {
                                let cur = state.options.get_untracked().aspect_idx;
                                state.set_aspect_idx((cur + 1) % ASPECT_LABELS.len());
                            },
                        ))
                        // Crop
                        .child(cycle_row(
                            "Crop",
                            move || state.options.get().crop_idx != 0,
                            move || ASPECT_LABELS[state.options.get().crop_idx].to_owned(),
                            move || state.set_crop_idx(0),
                            move || {
                                let cur = state.options.get_untracked().crop_idx;
                                let next = if cur == 0 {
                                    ASPECT_LABELS.len() - 1
                                } else {
                                    cur - 1
                                };
                                state.set_crop_idx(next);
                            },
                            move || {
                                let cur = state.options.get_untracked().crop_idx;
                                state.set_crop_idx((cur + 1) % ASPECT_LABELS.len());
                            },
                        ))
                        // Rotate
                        .child(action_pair_row(
                            "Rotate",
                            move || state.options.get().rotate != 0,
                            move || state.reset_rotate(),
                            Icon::RotateLeft,
                            "Rotate Left",
                            move || state.rotate_by(-90),
                            Icon::RotateRight,
                            "Rotate Right",
                            move || state.rotate_by(90),
                        ))
                        // Flip
                        .child(action_pair_row(
                            "Flip",
                            move || {
                                let o = state.options.get();
                                o.flip_h || o.flip_v
                            },
                            move || state.reset_flip(),
                            Icon::FlipH,
                            "Flip Horizontally",
                            move || state.toggle_flip_h(),
                            Icon::FlipV,
                            "Flip Vertically",
                            move || state.toggle_flip_v(),
                        ))
                        // Zoom
                        .child(stepper_row(
                            "Zoom",
                            move || state.options.get().zoom.abs() > 0.001,
                            move || format!("{:.2}", state.options.get().zoom),
                            move || state.set_zoom(0.0),
                            move || state.set_zoom(state.options.get_untracked().zoom - 0.05),
                            move || state.set_zoom(state.options.get_untracked().zoom + 0.05),
                        ))
                        // Contrast
                        .child(stepper_row(
                            "Contrast",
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
                        // Brightness
                        .child(stepper_row(
                            "Brightness",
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
                        // Gamma
                        .child(stepper_row(
                            "Gamma",
                            move || state.options.get().gamma != 0,
                            move || format!("{}", state.options.get().gamma),
                            move || state.set_eq("gamma", 0),
                            move || state.set_eq("gamma", state.options.get_untracked().gamma - 1),
                            move || state.set_eq("gamma", state.options.get_untracked().gamma + 1),
                        ))
                        // Saturation
                        .child(stepper_row(
                            "Saturation",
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
                        // Hue
                        .child(stepper_row(
                            "Hue",
                            move || state.options.get().hue != 0,
                            move || format!("{}", state.options.get().hue),
                            move || state.set_eq("hue", 0),
                            move || state.set_eq("hue", state.options.get_untracked().hue - 1),
                            move || state.set_eq("hue", state.options.get_untracked().hue + 1),
                        ))
                        // Subtitle Delay
                        .child(stepper_row(
                            "Subtitle Delay",
                            move || state.options.get().sub_delay.abs() > 0.001,
                            move || format!("{:.1}s", state.options.get().sub_delay),
                            move || state.set_sub_delay(0.0),
                            move || {
                                state.set_sub_delay(state.options.get_untracked().sub_delay - 0.1)
                            },
                            move || {
                                state.set_sub_delay(state.options.get_untracked().sub_delay + 0.1)
                            },
                        ))
                        // Audio Delay
                        .child(stepper_row(
                            "Audio Delay",
                            move || state.options.get().audio_delay.abs() > 0.001,
                            move || format!("{:.1}s", state.options.get().audio_delay),
                            move || state.set_audio_delay(0.0),
                            move || {
                                state.set_audio_delay(
                                    state.options.get_untracked().audio_delay - 0.1,
                                )
                            },
                            move || {
                                state.set_audio_delay(
                                    state.options.get_untracked().audio_delay + 0.1,
                                )
                            },
                        ))
                        // Playback Speed
                        .child(stepper_row(
                            "Playback Speed",
                            move || (state.speed.get() - 1.0).abs() > 0.001,
                            move || format!("{:.2}x", state.speed.get()),
                            move || state.set_speed(1.0),
                            move || state.set_speed(state.speed.get_untracked() - 0.25),
                            move || state.set_speed(state.speed.get_untracked() + 0.25),
                        )),
                ),
        )
}

fn reset_btn(dirty: impl Fn() -> bool + 'static, on_reset: impl Fn() + 'static) -> View {
    view()
        .w(px(26.0))
        .h(px(26.0))
        .rounded_md()
        .flex()
        .items_center()
        .justify_center()
        .cursor_pointer()
        .opacity(move || if dirty() { 1.0_f32 } else { 0.3_f32 })
        .hover(|s| s.bg(c_rgba(0xFFFFFF, 0.12)))
        .role(AccessibilityRole::Button)
        .label("Reset")
        .on_press(move |_: &PressEvent| on_reset())
        .child(icon(Icon::Undo, 14.0))
}

fn mini_btn(label: &'static str, on_click: impl Fn() + 'static) -> View {
    view()
        .w(px(30.0))
        .h(px(26.0))
        .rounded_md()
        .bg(c_rgba(0xFFFFFF, 0.10))
        .hover(|s| s.bg(c_rgba(0xFFFFFF, 0.18)))
        .active(|s| s.bg(c_rgba(ACCENT, 0.7)))
        .flex()
        .items_center()
        .justify_center()
        .cursor_pointer()
        .role(AccessibilityRole::Button)
        .label(label)
        .on_press(move |_: &PressEvent| on_click())
        .child(
            text(label)
                .text_size(px(13.0))
                .font_weight(FontWeight::BOLD)
                .text_color(c_rgb(TEXT_PRIMARY)),
        )
}

fn stepper_row(
    label: &'static str,
    dirty: impl Fn() -> bool + 'static,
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
        .gap(px(8.0))
        .child(
            view()
                .flex()
                .flex_row()
                .items_center()
                .gap(px(6.0))
                .child(reset_btn(dirty, on_reset))
                .child(
                    text(label)
                        .text_size(px(13.0))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(c_rgb(TEXT_PRIMARY)),
                ),
        )
        .child(
            view()
                .flex()
                .flex_row()
                .items_center()
                .gap(px(6.0))
                .child(
                    text(value_text)
                        .text_size(px(12.0))
                        .text_color(c_rgb(TEXT_SECONDARY))
                        .w(px(46.0)),
                )
                .child(mini_btn("−", on_dec))
                .child(mini_btn("+", on_inc)),
        )
}

fn cycle_row(
    label: &'static str,
    dirty: impl Fn() -> bool + 'static,
    value_text: impl Fn() -> String + 'static,
    on_reset: impl Fn() + 'static,
    on_prev: impl Fn() + 'static,
    on_next: impl Fn() + 'static,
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
                .child(reset_btn(dirty, on_reset))
                .child(
                    text(label)
                        .text_size(px(13.0))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(c_rgb(TEXT_PRIMARY)),
                ),
        )
        .child(
            view()
                .flex()
                .flex_row()
                .items_center()
                .gap(px(6.0))
                .child(mini_btn("‹", on_prev))
                .child(
                    view()
                        .w(px(66.0))
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(
                            text(value_text)
                                .text_size(px(12.0))
                                .text_color(c_rgb(TEXT_PRIMARY)),
                        ),
                )
                .child(mini_btn("›", on_next)),
        )
}

#[allow(clippy::too_many_arguments)]
fn action_pair_row(
    label: &'static str,
    dirty: impl Fn() -> bool + 'static,
    on_reset: impl Fn() + 'static,
    left_icon: Icon,
    left_label: &'static str,
    on_left: impl Fn() + 'static,
    right_icon: Icon,
    right_label: &'static str,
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
                .child(reset_btn(dirty, on_reset))
                .child(
                    text(label)
                        .text_size(px(13.0))
                        .font_weight(FontWeight::MEDIUM)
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
                        .w(px(46.0))
                        .h(px(28.0))
                        .rounded_md()
                        .bg(c_rgba(0xFFFFFF, 0.10))
                        .hover(|s| s.bg(c_rgba(0xFFFFFF, 0.18)))
                        .flex()
                        .items_center()
                        .justify_center()
                        .cursor_pointer()
                        .role(AccessibilityRole::Button)
                        .label(left_label)
                        .on_press(move |_: &PressEvent| on_left())
                        .child(icon(left_icon, 15.0)),
                )
                .child(
                    view()
                        .w(px(46.0))
                        .h(px(28.0))
                        .rounded_md()
                        .bg(c_rgba(0xFFFFFF, 0.10))
                        .hover(|s| s.bg(c_rgba(0xFFFFFF, 0.18)))
                        .flex()
                        .items_center()
                        .justify_center()
                        .cursor_pointer()
                        .role(AccessibilityRole::Button)
                        .label(right_label)
                        .on_press(move |_: &PressEvent| on_right())
                        .child(icon(right_icon, 15.0)),
                ),
        )
        .hover(|s| s.border_color(c_rgb(TEXT_MUTED)))
}
