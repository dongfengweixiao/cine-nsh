//! Preferences modal dialog with Adwaita boxed cards, `nsh-longbridge` controls, and
//! cross-platform color picker (`nsh_base::color_picker`) + native font picker.

use nsh_base::{
    ColorChannel, ColorFormat, ColorPickerEvent, ColorSpace, color_area, color_eye_dropper,
    color_field, color_picker, color_slider,
};
use nsh_core::prelude::*;
use nsh_longbridge::{
    ButtonVariant, Size, button as lb_button, input as lb_input, number_input, popover,
};
use serde_json::json;

use crate::{
    config::{PrimaryClickAction, SecondaryClickAction, format_mpv_hex_rgba, parse_mpv_hex_rgba},
    state::CineState,
    ui::{
        components::{
            adw_switch, boxed_card, circular_icon_button, dialog_card, dropdown_select_row,
            modal_header, switch_row,
        },
        icons::{Icon, icon},
        theme::{ADW_CARD_BG, TEXT_PRIMARY, TEXT_SECONDARY, c_rgb, c_rgba, card_divider},
    },
};

const PRIMARY_CLICK_OPTIONS: &[PrimaryClickAction] = &[
    PrimaryClickAction::PlayPause,
    PrimaryClickAction::FocusPlayPause,
    PrimaryClickAction::Bypass,
];

const SECONDARY_CLICK_OPTIONS: &[SecondaryClickAction] = &[
    SecondaryClickAction::PlayPause,
    SecondaryClickAction::ContextMenu,
    SecondaryClickAction::Bypass,
];

pub(super) fn preferences_dialog(state: CineState) -> View {
    let sub_lang_sig = signal(state.settings.get_untracked().subtitle_languages);
    let audio_lang_sig = signal(state.settings.get_untracked().audio_languages);
    let lang_example = state.t("Example: en,es,pt");

    dialog_card(514.0, 620.0)
        .h(move || px((window().height.0 - 44.0).clamp(280.0, 620.0)))
        .child(modal_header(state.t("Preferences"), state))
        .child(
            scroll().flex_1().child(
                view()
                    .w_full()
                    .px(px(16.0))
                    .pt(px(4.0))
                    .pb(px(18.0))
                    .flex()
                    .flex_col()
                    .gap(px(14.0))
                    // Group 1: Playback, Window & Hardware
                    .child(
                        boxed_card()
                            .child(switch_row(
                                state.t("Open New Window for New Files"),
                                None,
                                move || state.settings.get().open_new_windows,
                                move |v| state.update_settings(|s| s.open_new_windows = v),
                            ))
                            .child(card_divider())
                            .child(switch_row(
                                state.t("Seek Bar Thumbnail"),
                                None,
                                move || state.settings.get().thumbnail_preview,
                                move |v| state.update_settings(|s| s.thumbnail_preview = v),
                            ))
                            .child(card_divider())
                            .child(switch_row(
                                state.t("Normalize Volume"),
                                None,
                                move || state.settings.get().normalize_volume,
                                move |v| state.update_settings(|s| s.normalize_volume = v),
                            ))
                            .child(card_divider())
                            .child(switch_row(
                                state.t("Auto Window Resize"),
                                Some(state.t("Adapt window size when changing videos")),
                                move || state.settings.get().auto_window_resize,
                                move |v| state.update_settings(|s| s.auto_window_resize = v),
                            ))
                            .child(card_divider())
                            .child(switch_row(
                                state.t("Graphics Offload"),
                                Some(state.t(
                                    "Reduces resource usage; disable if you encounter playback issues",
                                )),
                                move || state.settings.get().graphics_offload,
                                move |v| state.update_settings(|s| s.graphics_offload = v),
                            ))
                            .child(card_divider())
                            .child(switch_row(
                                state.t("Hardware Acceleration"),
                                Some(state.t("Use GPU for video decoding when available")),
                                move || state.settings.get().hwdec,
                                move |v| state.update_settings(|s| s.hwdec = v),
                            ))
                            .child(card_divider())
                            .child(switch_row(
                                state.t("Restore Saved Session"),
                                Some(state.t(
                                    "Pick up where you left off after saving from the menu",
                                )),
                                move || state.settings.get().save_session,
                                move |v| state.update_settings(|s| s.save_session = v),
                            ))
                            .child(card_divider())
                            .child(switch_row(
                                state.t("Save Video Position on Close"),
                                Some(state.t(
                                    "Also save options like brightness, subtitle delay, etc.",
                                )),
                                move || state.settings.get().save_video_position,
                                move |v| state.update_settings(|s| s.save_video_position = v),
                            )),
                    )
                    // Group 2: Subtitles
                    .child(
                        boxed_card()
                            .child(pref_color_row(
                                state,
                                state.t("Subtitle Color"),
                                "subtitle_color",
                                move || state.settings.get().subtitle_color,
                                move || {
                                    state.update_settings(|s| {
                                        s.subtitle_color = "#ebebeb".to_owned();
                                    });
                                },
                            ))
                            .child(card_divider())
                            .child(pref_font_row(state))
                            .child(card_divider())
                            .child(pref_scale_row(state))
                            .child(card_divider())
                            .child(pref_sub_bg_row(state)),
                    )
                    // Group 3: Mouse Click Actions (unified generic dropdown component)
                    .child(
                        boxed_card()
                            .child(dropdown_select_row(
                                state,
                                "left_click",
                                state.t("Left Click"),
                                PRIMARY_CLICK_OPTIONS,
                                PrimaryClickAction::label,
                                move || state.settings.get().left_click,
                                move |opt| state.update_settings(|s| s.left_click = opt),
                            ))
                            .child(card_divider())
                            .child(dropdown_select_row(
                                state,
                                "right_click",
                                state.t("Right Click"),
                                SECONDARY_CLICK_OPTIONS,
                                SecondaryClickAction::label,
                                move || state.settings.get().right_click,
                                move |opt| state.update_settings(|s| s.right_click = opt),
                            )),
                    )
                    // Group 4: Preferred Subtitle & Audio Languages
                    .child(
                        boxed_card()
                            .child(pref_lang_entry_row(
                                state.t("Preferred Subtitle Languages"),
                                lang_example.clone(),
                                sub_lang_sig,
                                move |val| {
                                    sub_lang_sig.set(val.clone());
                                    state.update_settings(|s| s.subtitle_languages = val);
                                },
                            ))
                            .child(card_divider())
                            .child(pref_lang_entry_row(
                                state.t("Preferred Audio Languages"),
                                lang_example,
                                audio_lang_sig,
                                move |val| {
                                    audio_lang_sig.set(val.clone());
                                    state.update_settings(|s| s.audio_languages = val);
                                },
                            )),
                    )
                    // Bottom card: Open Config Folder >
                    .child({
                        let cfg_label = state.t("Open Config Folder");
                        lb_button()
                            .variant(ButtonVariant::Secondary)
                            .accessibility_label(Some(SharedString::from(cfg_label.clone())))
                            .w_full()
                            .h(px(48.0))
                            .px(px(16.0))
                            .rounded_xl()
                            .bg(c_rgb(ADW_CARD_BG))
                            .border_1()
                            .border_color(c_rgba(0xFFFFFF, 0.06))
                            .hover(|s| s.bg(c_rgba(0xFFFFFF, 0.12)))
                            .active(|s| s.bg(c_rgba(0xFFFFFF, 0.18)))
                            .on_press(move |_: &_| state.open_config_folder())
                            .child(
                                text(cfg_label)
                                    .text_size(px(14.0))
                                    .font_weight(FontWeight::BOLD)
                                    .text_color(c_rgb(TEXT_PRIMARY)),
                            )
                            .child(icon(Icon::ChevronRight, 14.0))
                    }),
            ),
        )
}

fn mpv_hex_to_hsla(hex: &str) -> Hsla {
    let (r, g, b, a) = parse_mpv_hex_rgba(hex);
    let r8 = (r.clamp(0.0, 1.0) * 255.0).round() as u32;
    let g8 = (g.clamp(0.0, 1.0) * 255.0).round() as u32;
    let b8 = (b.clamp(0.0, 1.0) * 255.0).round() as u32;
    c_rgba((r8 << 16) | (g8 << 8) | b8, a.clamp(0.15, 1.0))
}

fn hsla_to_mpv_hex(c: Hsla) -> String {
    let rgba = c.to_rgb();
    format_mpv_hex_rgba(rgba.r, rgba.g, rgba.b, rgba.a)
}

fn color_picker_popover_content(
    color_hex: impl Fn() -> String + Copy + 'static,
    on_apply: impl Fn(String) + Copy + 'static,
) -> View {
    let thumb = "size-4 rounded-full border-2 border-white";
    view().w(px(236.0)).child(
        color_picker()
            .value(move || mpv_hex_to_hsla(&color_hex()))
            .format(ColorFormat::Hex)
            .on_change(move |e: &ColorPickerEvent| {
                if let ColorPickerEvent::Change(hsla, _) = e {
                    on_apply(hsla_to_mpv_hex(*hsla));
                }
            })
            .flex()
            .flex_col()
            .gap(px(10.0))
            .child(
                color_area()
                    .accessibility_label("Color")
                    .h(px(136.0))
                    .w_full()
                    .panel_class(Some(SharedString::from("rounded-lg")))
                    .thumb_class(Some(SharedString::from(thumb)))
                    .fill_thumb(true),
            )
            .child(
                color_slider()
                    .color_space(ColorSpace::Hsb)
                    .channel(ColorChannel::Hue)
                    .accessibility_label("Hue")
                    .h(px(18.0))
                    .w_full()
                    .justify_center()
                    .px(px(6.0))
                    .track_class(Some(SharedString::from("h-2.5 rounded-full")))
                    .thumb_class(Some(SharedString::from(thumb)))
                    .fill_thumb(true),
            )
            .child(
                color_slider()
                    .color_space(ColorSpace::Hsb)
                    .channel(ColorChannel::Alpha)
                    .accessibility_label("Alpha")
                    .h(px(18.0))
                    .w_full()
                    .justify_center()
                    .px(px(6.0))
                    .track_class(Some(SharedString::from("h-2.5 rounded-full")))
                    .thumb_class(Some(SharedString::from(thumb)))
                    .fill_thumb(true),
            )
            .child(
                view()
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(px(8.0))
                    .child(
                        color_field()
                            .format(ColorFormat::Hex)
                            .accessibility_label("Hex")
                            .flex_1()
                            .h(px(30.0))
                            .px(px(8.0))
                            .rounded_md()
                            .border_1()
                            .border_color(c_rgba(0xFFFFFF, 0.16))
                            .text_color(c_rgb(TEXT_PRIMARY))
                            .text_size(px(12.5)),
                    )
                    .child(
                        color_eye_dropper()
                            .accessibility_label("Pick color from screen")
                            .app_class(Some(SharedString::from(
                                "h-7 px-2 rounded-md bg-white/10 hover:bg-white/20 disabled:hidden items-center justify-center",
                            )))
                            .child(
                                text("Pick")
                                    .text_size(px(11.5))
                                    .text_color(c_rgb(TEXT_PRIMARY)),
                            ),
                    ),
            ),
    )
}

fn pref_color_row(
    state: CineState,
    title: String,
    key: &'static str,
    color_hex: impl Fn() -> String + Copy + 'static,
    on_reset: impl Fn() + 'static,
) -> View {
    let swatch_trigger = lb_button()
        .variant(ButtonVariant::Outline)
        .accessibility_label(Some(SharedString::from(title.clone())))
        .w(px(46.0))
        .h(px(30.0))
        .p(px(3.0))
        .rounded_lg()
        .bg(c_rgba(0xFFFFFF, 0.10))
        .hover(|s| s.bg(c_rgba(0xFFFFFF, 0.18)))
        .border_1()
        .border_color(c_rgba(0xFFFFFF, 0.16))
        .child(
            view()
                .size_full()
                .rounded(px(5.0))
                .bg(move || mpv_hex_to_hsla(&color_hex())),
        );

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
            text(title)
                .text_size(px(14.0))
                .font_weight(FontWeight::NORMAL)
                .text_color(c_rgb(TEXT_PRIMARY)),
        )
        .child(
            view()
                .flex()
                .flex_row()
                .items_center()
                .gap(px(10.0))
                .child(
                    popover()
                        .align(Align::End)
                        .style(|s| s.w(px(260.0)).p(px(12.0)))
                        .trigger(swatch_trigger)
                        .child(color_picker_popover_content(color_hex, move |hex| {
                            state.update_settings(|s| match key {
                                "subtitle_color" => s.subtitle_color = hex,
                                "subtitle_bg_color" => s.subtitle_bg_color = hex,
                                _ => {}
                            });
                        })),
                )
                .child(circular_icon_button(
                    Icon::Undo,
                    14.0,
                    30.0,
                    0.10,
                    state.t("Reset"),
                    on_reset,
                )),
        )
}

fn pref_font_row(state: CineState) -> View {
    let title = state.t("Subtitle Font");
    let picker_title = title.clone();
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
            view()
                .flex()
                .flex_row()
                .items_center()
                .gap(px(10.0))
                .child(
                    view()
                        .px(px(10.0))
                        .py(px(6.0))
                        .rounded_lg()
                        .hover(|s| s.bg(c_rgba(0xFFFFFF, 0.10)))
                        .cursor_pointer()
                        .role(AccessibilityRole::Button)
                        .label(title)
                        .on_press(move |_: &PressEvent| {
                            state.send_mpv("pick_font", json!({ "title": picker_title }));
                        })
                        .child(
                            text(move || state.settings.get().subtitle_font)
                                .text_size(px(13.5))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(c_rgb(TEXT_PRIMARY)),
                        ),
                )
                .child(circular_icon_button(
                    Icon::Undo,
                    14.0,
                    30.0,
                    0.10,
                    state.t("Reset"),
                    move || {
                        state.update_settings(|s| {
                            s.subtitle_font = "Adwaita Sans SemiBold".to_owned();
                        });
                    },
                )),
        )
}

fn pref_sub_bg_row(state: CineState) -> View {
    let title = state.t("Subtitle Background");
    let bg_swatch_trigger = lb_button()
        .variant(ButtonVariant::Outline)
        .disabled(move || !state.settings.get().subtitle_bg)
        .accessibility_label(Some(SharedString::from(
            state.t("Subtitle Background Color"),
        )))
        .w(px(46.0))
        .h(px(30.0))
        .p(px(3.0))
        .rounded_lg()
        .bg(c_rgba(0xFFFFFF, 0.08))
        .border_1()
        .border_color(c_rgba(0xFFFFFF, 0.14))
        .child(
            view()
                .size_full()
                .rounded(px(5.0))
                .bg(move || mpv_hex_to_hsla(&state.settings.get().subtitle_bg_color)),
        );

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
        .on_press(move |_: &PressEvent| {
            let next = !state.settings.get_untracked().subtitle_bg;
            state.update_settings(|s| s.subtitle_bg = next);
        })
        .child(
            text(title.clone())
                .text_size(px(14.0))
                .text_color(c_rgb(TEXT_PRIMARY)),
        )
        .child(
            view()
                .flex()
                .flex_row()
                .items_center()
                .gap(px(12.0))
                .on_press(|_: &PressEvent| {})
                .child(
                    popover()
                        .align(Align::End)
                        .style(|s| s.w(px(260.0)).p(px(12.0)))
                        .trigger(bg_swatch_trigger)
                        .child(color_picker_popover_content(
                            move || state.settings.get().subtitle_bg_color,
                            move |hex| {
                                state.update_settings(|s| s.subtitle_bg_color = hex);
                            },
                        )),
                )
                .child(adw_switch(
                    title,
                    move || state.settings.get().subtitle_bg,
                    move |v| state.update_settings(|s| s.subtitle_bg = v),
                )),
        )
}

fn pref_lang_entry_row(
    title: impl Into<String>,
    placeholder: impl Into<String>,
    val: Signal<String>,
    on_change: impl Fn(String) + 'static,
) -> View {
    let title_str = title.into();
    view()
        .w_full()
        .px(px(14.0))
        .py(px(10.0))
        .flex()
        .flex_col()
        .gap(px(4.0))
        .child(
            text(title_str.clone())
                .text_size(px(11.5))
                .text_color(c_rgb(TEXT_SECONDARY)),
        )
        .child(
            lb_input()
                .size(Size::Sm)
                .w_full()
                .accessibility_label(Some(SharedString::from(title_str)))
                .placeholder(Some(SharedString::from(placeholder.into())))
                .value(move || Some(SharedString::from(val.get())))
                .on_change(move |v: &String| on_change(v.clone())),
        )
}

fn pref_scale_row(state: CineState) -> View {
    let title = state.t("Subtitle Scale");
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
            number_input()
                .size(Size::Sm)
                .w(px(128.0))
                .min(Some(0.1))
                .max(Some(3.0))
                .step(0.05)
                .accessibility_label(Some(SharedString::from(title)))
                .value(move || Some(state.settings.get().subtitle_scale))
                .on_change(move |v: &Option<f64>| {
                    if let Some(next) = v {
                        let rounded = (next.clamp(0.1, 3.0) * 100.0).round() / 100.0;
                        state.update_settings(|s| s.subtitle_scale = rounded);
                    }
                }),
        )
}
