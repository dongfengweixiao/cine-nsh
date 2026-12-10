//! About Cine H modal dialog.

use nsh_core::prelude::*;

use crate::{
    config::{APP_ID, APP_NAME, APP_VERSION},
    state::CineState,
    ui::{
        components::{boxed_card, dialog_card, modal_header},
        icons::app_logo,
        theme::{
            ACCENT, ACCENT_STANDALONE, TEXT_MUTED, TEXT_PRIMARY, TEXT_SECONDARY, c_rgb, c_rgba,
            card_divider,
        },
    },
};

pub(super) fn about_dialog(state: CineState) -> View {
    dialog_card(400.0, 460.0)
        .child(modal_header(state.t("About Cine H"), state))
        .child(
            view()
                .w_full()
                .px(px(24.0))
                .pt(px(8.0))
                .pb(px(24.0))
                .flex()
                .flex_col()
                .items_center()
                .gap(px(10.0))
                .child(app_logo(84.0))
                .child(
                    text(APP_NAME)
                        .text_size(px(22.0))
                        .font_weight(FontWeight::BOLD)
                        .text_color(c_rgb(TEXT_PRIMARY)),
                )
                .child(
                    view()
                        .px(px(12.0))
                        .py(px(4.0))
                        .rounded_full()
                        .bg(c_rgba(ACCENT, 0.22))
                        .child(
                            text(APP_VERSION)
                                .text_size(px(12.0))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(c_rgb(ACCENT_STANDALONE)),
                        ),
                )
                .child(
                    text(state.t("Rust + NSH (Native Shell) + libmpv"))
                        .text_size(px(13.0))
                        .text_color(c_rgb(TEXT_SECONDARY)),
                )
                .child(
                    text(state.t(
                        "Clean, distraction-free video player powered by libmpv OpenGL rendering inside a native Rust NSH shell.",
                    ))
                    .text_size(px(12.0))
                    .text_color(c_rgb(TEXT_MUTED)),
                )
                .child(
                    boxed_card()
                        .mt(px(6.0))
                        .child(about_meta_row(state.t("Application ID"), APP_ID))
                        .child(card_divider())
                        .child(about_meta_row(state.t("License"), "GPL-3.0-or-later"))
                        .child(card_divider())
                        .child(about_meta_row(
                            state.t("Acknowledgements"),
                            "MPV · GTK4 · NSH",
                        )),
                ),
        )
}

fn about_meta_row(key: String, val: &'static str) -> View {
    view()
        .w_full()
        .px(px(14.0))
        .py(px(10.0))
        .flex()
        .flex_row()
        .items_center()
        .justify_between()
        .child(
            text(key)
                .text_size(px(13.0))
                .text_color(c_rgb(TEXT_PRIMARY)),
        )
        .child(
            text(val)
                .text_size(px(12.5))
                .text_color(c_rgb(TEXT_SECONDARY)),
        )
}
