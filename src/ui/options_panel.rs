//! Video Options popover matching original Cine's `src/options.blp` & `src/options.py`.
//!
//! Controls: Reset All, Aspect Ratio dropdown, Crop dropdown, Rotate Left/Right,
//! Flip H/V (GLSL shaders), Zoom, Contrast, Brightness, Gamma, Saturation, Hue,
//! Subtitle Delay, Audio Delay, and Playback Speed.

use nsh_core::prelude::*;

use crate::{
    config::ASPECT_LABELS,
    state::CineState,
    ui::{
        icons::{Icon, icon},
        theme::{
            ACCENT, BG_ELEVATED, TEXT_MUTED, TEXT_PRIMARY, TEXT_SECONDARY, c_rgb, c_rgba,
            popover_bg, separator_line,
        },
    },
};

pub fn options_panel(state: CineState) -> View {
    view()
        .w(px(348.0))
        .h(move || px((window().height.0 - 144.0).clamp(220.0, 540.0)))
        .p(px(12.0))
        .rounded_xl()
        .bg(popover_bg())
        .border_1()
        .border_color(c_rgba(0xFFFFFF, 0.14))
        .flex()
        .flex_col()
        .gap(px(8.0))
        .on_press(move |_: &PressEvent| {
            state.options_dropdown.set(None);
        })
        // Top full-width Reset All button (matches `options.blp`)
        .child(
            view()
                .w_full()
                .py(px(8.0))
                .rounded_lg()
                .bg(c_rgba(0xFFFFFF, 0.10))
                .hover(|s| s.bg(c_rgba(0xFFFFFF, 0.18)))
                .active(|s| s.bg(c_rgba(0xFFFFFF, 0.24)))
                .opacity(move || {
                    if state.options.get().has_any_modified(state.speed.get()) {
                        1.0_f32
                    } else {
                        0.45_f32
                    }
                })
                .flex()
                .items_center()
                .justify_center()
                .cursor_pointer()
                .role(AccessibilityRole::Button)
                .label(state.t("Reset All"))
                .on_press(move |_: &PressEvent| {
                    state.options_dropdown.set(None);
                    if state.options.get_untracked().has_any_modified(state.speed.get_untracked()) {
                        state.reset_all_options();
                    }
                })
                .child(
                    text(move || state.t("Reset All"))
                        .text_size(px(13.0))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(c_rgb(TEXT_PRIMARY)),
                ),
        )
        .child(separator_line())
        .child(
            scroll().flex_1().child(
                view()
                    .w_full()
                    .flex()
                    .flex_col()
                    .gap(px(8.0))
                    .pb(px(4.0))
                    // Aspect Ratio dropdown
                    .child(dropdown_row(
                        state,
                        "aspect",
                        "Aspect Ratio",
                        "Reset Aspect Ratio",
                        "Select Aspect Ratio",
                        move || state.options.get().aspect_idx != 0,
                        move || {
                            let idx = state.options.get().aspect_idx;
                            if idx == 0 {
                                state.t("Original")
                            } else {
                                ASPECT_LABELS[idx].to_owned()
                            }
                        },
                        move || state.options.get().aspect_idx,
                        move || state.set_aspect_idx(0),
                        move |idx| state.set_aspect_idx(idx),
                    ))
                    // Crop dropdown
                    .child(dropdown_row(
                        state,
                        "crop",
                        "Crop",
                        "Reset Crop",
                        "Select Crop",
                        move || {
                            let o = state.options.get();
                            o.crop_idx != 0 || o.custom_crop
                        },
                        move || {
                            let o = state.options.get();
                            if o.crop_idx == 0 && o.custom_crop {
                                state.t("Custom")
                            } else if o.crop_idx == 0 {
                                state.t("Original")
                            } else {
                                ASPECT_LABELS[o.crop_idx].to_owned()
                            }
                        },
                        move || state.options.get().crop_idx,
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
                        move || format!("{:.1}s", state.options.get().sub_delay),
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
                        move || format!("{:.1}s", state.options.get().audio_delay),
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
                        move || format!("{:.2}x", state.speed.get()),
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
) -> View {
    view()
        .w(px(26.0))
        .h(px(26.0))
        .rounded_md()
        .flex()
        .items_center()
        .justify_center()
        .cursor_pointer()
        .opacity(move || if dirty() { 1.0_f32 } else { 0.35_f32 })
        .hover(|s| s.bg(c_rgba(0xFFFFFF, 0.12)))
        .role(AccessibilityRole::Button)
        .label(a11y_label.into())
        .on_press(move |_: &PressEvent| {
            if dirty() {
                on_reset();
            }
        })
        .child(icon(Icon::Undo, 14.0))
}

fn spin_step_btn(
    glyph: &'static str,
    a11y_label: impl Into<String>,
    on_click: impl Fn() + 'static,
) -> View {
    view()
        .w(px(40.0))
        .h(px(28.0))
        .rounded_md()
        .bg(c_rgba(0xFFFFFF, 0.10))
        .hover(|s| s.bg(c_rgba(0xFFFFFF, 0.18)))
        .active(|s| s.bg(c_rgba(ACCENT, 0.72)))
        .flex()
        .items_center()
        .justify_center()
        .cursor_pointer()
        .role(AccessibilityRole::Button)
        .label(a11y_label.into())
        .on_press(move |_: &PressEvent| on_click())
        .child(
            text(glyph)
                .text_size(px(14.0))
                .font_weight(FontWeight::BOLD)
                .text_color(c_rgb(TEXT_PRIMARY)),
        )
}

#[allow(clippy::too_many_arguments)]
fn dropdown_row(
    state: CineState,
    key: &'static str,
    label: &'static str,
    reset_label: &'static str,
    trigger_label: &'static str,
    dirty: impl Fn() -> bool + Copy + 'static,
    value_text: impl Fn() -> String + 'static,
    selected_idx: impl Fn() -> usize + Copy + 'static,
    on_reset: impl Fn() + 'static,
    on_select: impl Fn(usize) + Copy + 'static,
) -> View {
    view()
        .w_full()
        .flex()
        .flex_col()
        .gap(px(4.0))
        .child(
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
                                .text_size(px(13.0))
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(c_rgb(TEXT_PRIMARY)),
                        ),
                )
                .child(
                    view()
                        .w(px(108.0))
                        .h(px(28.0))
                        .px(px(10.0))
                        .rounded_md()
                        .bg(move || {
                            if state.options_dropdown.get() == Some(key) {
                                c_rgba(0xFFFFFF, 0.20)
                            } else {
                                c_rgba(0xFFFFFF, 0.10)
                            }
                        })
                        .hover(|s| s.bg(c_rgba(0xFFFFFF, 0.18)))
                        .flex()
                        .flex_row()
                        .items_center()
                        .justify_between()
                        .cursor_pointer()
                        .role(AccessibilityRole::Button)
                        .label(state.t(trigger_label))
                        .on_press(move |_: &PressEvent| {
                            state.options_dropdown.update(|cur| {
                                if *cur == Some(key) {
                                    *cur = None;
                                } else {
                                    *cur = Some(key);
                                }
                            });
                        })
                        .child(
                            text(value_text)
                                .text_size(px(12.0))
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(c_rgb(TEXT_PRIMARY)),
                        )
                        .child(
                            text(move || {
                                if state.options_dropdown.get() == Some(key) {
                                    "▴"
                                } else {
                                    "▾"
                                }
                            })
                            .text_size(px(11.0))
                            .text_color(c_rgb(TEXT_SECONDARY)),
                        ),
                ),
        )
        .child(when(
            move || state.options_dropdown.get() == Some(key),
            move || {
                let mut grid = view()
                    .w_full()
                    .p(px(6.0))
                    .rounded_lg()
                    .bg(c_rgb(BG_ELEVATED))
                    .border_1()
                    .border_color(c_rgba(0xFFFFFF, 0.12))
                    .flex()
                    .flex_row()
                    .flex_wrap()
                    .gap(px(4.0))
                    .on_press(|_: &PressEvent| {});

                let cur = selected_idx();
                let localized_label = state.t(label);
                for (i, preset) in ASPECT_LABELS.iter().enumerate() {
                    let is_sel = cur == i;
                    let preset_text = if i == 0 {
                        state.t("Original")
                    } else {
                        (*preset).to_owned()
                    };
                    let a11y = format!("{localized_label}: {preset_text}");
                    grid = grid.child(
                        view()
                            .px(px(10.0))
                            .py(px(5.0))
                            .rounded_md()
                            .bg(if is_sel {
                                c_rgba(ACCENT, 0.35)
                            } else {
                                c_rgba(0xFFFFFF, 0.06)
                            })
                            .hover(|s| s.bg(c_rgba(0xFFFFFF, 0.16)))
                            .border_1()
                            .border_color(if is_sel {
                                c_rgba(ACCENT, 0.85)
                            } else {
                                c_rgba(0xFFFFFF, 0.0)
                            })
                            .cursor_pointer()
                            .role(AccessibilityRole::Button)
                            .label(a11y)
                            .on_press(move |_: &PressEvent| {
                                on_select(i);
                                state.options_dropdown.set(None);
                            })
                            .child(
                                text(preset_text)
                                    .text_size(px(12.0))
                                    .font_weight(if is_sel {
                                        FontWeight::SEMIBOLD
                                    } else {
                                        FontWeight::NORMAL
                                    })
                                    .text_color(c_rgb(TEXT_PRIMARY)),
                            ),
                    );
                }

                grid
            },
        ))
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
                    view()
                        .w(px(48.0))
                        .flex()
                        .items_end()
                        .justify_center()
                        .child(
                            text(value_text)
                                .text_size(px(12.0))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(c_rgb(TEXT_SECONDARY)),
                        ),
                )
                .child(spin_step_btn("−", state.t(dec_label), on_dec))
                .child(spin_step_btn("+", state.t(inc_label), on_inc)),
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
    left_active: impl Fn() -> bool + 'static,
    on_left: impl Fn() + 'static,
    right_icon: Icon,
    right_label: &'static str,
    right_active: impl Fn() -> bool + 'static,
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
                        .text_size(px(13.0))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(c_rgb(TEXT_PRIMARY)),
                )
                .child(
                    text(move || badge().unwrap_or_default())
                        .text_size(px(11.0))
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
                    view()
                        .w(px(50.0))
                        .h(px(28.0))
                        .rounded_md()
                        .bg(move || {
                            if left_active() {
                                c_rgba(ACCENT, 0.45)
                            } else {
                                c_rgba(0xFFFFFF, 0.10)
                            }
                        })
                        .hover(|s| s.bg(c_rgba(0xFFFFFF, 0.18)))
                        .active(|s| s.bg(c_rgba(ACCENT, 0.72)))
                        .flex()
                        .items_center()
                        .justify_center()
                        .cursor_pointer()
                        .role(AccessibilityRole::Button)
                        .label(state.t(left_label))
                        .on_press(move |_: &PressEvent| on_left())
                        .child(icon(left_icon, 15.0)),
                )
                .child(
                    view()
                        .w(px(50.0))
                        .h(px(28.0))
                        .rounded_md()
                        .bg(move || {
                            if right_active() {
                                c_rgba(ACCENT, 0.45)
                            } else {
                                c_rgba(0xFFFFFF, 0.10)
                            }
                        })
                        .hover(|s| s.bg(c_rgba(0xFFFFFF, 0.18)))
                        .active(|s| s.bg(c_rgba(ACCENT, 0.72)))
                        .flex()
                        .items_center()
                        .justify_center()
                        .cursor_pointer()
                        .role(AccessibilityRole::Button)
                        .label(state.t(right_label))
                        .on_press(move |_: &PressEvent| on_right())
                        .child(icon(right_icon, 15.0)),
                ),
        )
}
