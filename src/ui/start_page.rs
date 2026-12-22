//! Cine start page shown when no media is loaded (`idle-active == true`).
//! Aligned with `Cine/src/window.blp:447-512` and `orig_start.png`.

use nsh_core::prelude::*;

use crate::{
    config::APP_NAME,
    state::{ActiveModal, CineState},
    ui::{
        components::{primary_pill_button, secondary_pill_button},
        icons::{Icon, app_logo, icon_colored},
        theme::{
            BG_CANVAS, BG_START_BOTTOM, CINE_LIGHT_PILL, CINE_LIGHT_PILL_HOVER, TEXT_PRIMARY, c_rgb,
            c_rgba,
        },
    },
};

pub fn start_page(state: CineState) -> View {
    view()
        .absolute()
        .inset_0()
        .bg(c_rgb(BG_CANVAS))
        .bg_linear_to_b()
        .gradient_from(c_rgb(BG_CANVAS))
        .gradient_to(c_rgb(BG_START_BOTTOM))
        .window_drag(true)
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .gap(px(18.0))
        .p(px(28.0))
        .pt(px(48.0))
        .child(app_logo(120.0))
        .child(
            view()
                .flex()
                .flex_col()
                .items_center()
                .gap(px(8.0))
                .child(
                    text(APP_NAME)
                        .text_size(px(25.0))
                        .font_weight(FontWeight::BOLD)
                        .text_color(c_rgb(TEXT_PRIMARY)),
                )
                .child(
                    text(move || state.t("Drag and drop files here"))
                        .text_size(px(14.5))
                        .text_color(c_rgba(TEXT_PRIMARY, 0.88)),
                ),
        )
        .child(
            view()
                .w(px(196.0))
                .flex()
                .flex_col()
                .gap(px(12.0))
                .pt(px(10.0))
                .child(
                    view()
                        .w_full()
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap(px(5.0))
                        .child(
                            primary_pill_button(state.t("Open…"), move || {
                                state.prompt_open_files(false);
                            })
                            .flex_1(),
                        )
                        .child(
                            nsh_longbridge::button()
                                .variant(nsh_longbridge::ButtonVariant::Default)
                                .icon_only(true)
                                .accessibility_label(Some(SharedString::from(
                                    state.t("Watch History"),
                                )))
                                .w(px(44.0))
                                .h(px(44.0))
                                .rounded_full()
                                .bg(c_rgb(CINE_LIGHT_PILL))
                                .hover(|s| s.bg(c_rgb(CINE_LIGHT_PILL_HOVER)))
                                .active(|s| s.bg(c_rgb(0xCCCCCC)))
                                .tooltip(nsh_longbridge::tooltip().child(state.t("Watch History")))
                                .on_press(move |_: &_| {
                                    state.open_modal(ActiveModal::History);
                                })
                                .child(icon_colored(Icon::History, 18.0, "#000000")),
                        ),
                )
                .child(
                    secondary_pill_button(state.t("Open Folder"), move || {
                        state.prompt_open_folder(false);
                    })
                    .w_full(),
                )
                .child(
                    secondary_pill_button(state.t("Open URL"), move || {
                        state.open_modal(ActiveModal::OpenUrl { append: false });
                    })
                    .w_full(),
                ),
        )
}
