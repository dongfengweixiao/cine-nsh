//! About Cine NSH modal dialog powered by `nsh-longbridge` `Badge` & `DescriptionList`.

use nsh_core::prelude::*;
use nsh_longbridge::{
    BadgeVariant, Size, badge, description_details, description_item, description_list,
    description_term,
};

use crate::{
    config::{APP_ID, APP_NAME, APP_VERSION},
    state::CineState,
    ui::{
        components::{boxed_card, dialog_card, modal_header},
        icons::app_logo,
        theme::{TEXT_MUTED, TEXT_PRIMARY, TEXT_SECONDARY, c_rgb},
    },
};

pub(super) fn about_dialog(state: CineState) -> View {
    dialog_card(420.0, 480.0)
        .child(modal_header(state.t("About Cine NSH"), state))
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
                .child(badge().variant(BadgeVariant::Secondary).child(APP_VERSION))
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
                    boxed_card().mt(px(6.0)).p(px(14.0)).child(
                        description_list()
                            .size(Size::Sm)
                            .child(
                                description_item()
                                    .child(description_term().child(state.t("Application ID")))
                                    .child(description_details().child(APP_ID)),
                            )
                            .child(
                                description_item()
                                    .child(description_term().child(state.t("License")))
                                    .child(description_details().child("GPL-3.0-or-later")),
                            )
                            .child(
                                description_item()
                                    .child(description_term().child(state.t("Acknowledgements")))
                                    .child(description_details().child("MPV · GTK4 · NSH")),
                            ),
                    ),
                ),
        )
}
