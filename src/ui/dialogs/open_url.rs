//! Open / Add URL modal dialog.

use nsh_base::input;
use nsh_core::prelude::*;

use crate::{
    config::normalize_url_input,
    state::CineState,
    ui::{
        components::{boxed_card, dialog_card, modal_header, primary_pill_button},
        theme::{TEXT_MUTED, TEXT_PRIMARY, TEXT_SECONDARY, c_rgb, c_rgba},
    },
};

pub(super) fn open_url_dialog(state: CineState, append: bool) -> View {
    let url_value = signal(String::new());
    let title = state.t(if append { "Add URL" } else { "Open URL" });
    let action_label = state.t(if append { "Add" } else { "Open" });

    // Pre-fill from clipboard if it holds a URL with a scheme.
    spawn(async move {
        let clip = clipboard_string().await;
        let trimmed = clip.trim();
        if trimmed.contains("://") && url_value.get_untracked().is_empty() {
            url_value.set(trimmed.to_owned());
        }
    });

    let submit = move || {
        let raw = url_value.get_untracked();
        if let Some(normalized) = normalize_url_input(&raw) {
            state.load_single(&normalized, append);
            state.close_modal();
        }
    };

    dialog_card(450.0, 220.0)
        .child(modal_header(title, state))
        .child(
            view()
                .px(px(18.0))
                .pt(px(4.0))
                .pb(px(18.0))
                .flex()
                .flex_col()
                .items_center()
                .gap(px(16.0))
                .child(
                    boxed_card()
                        .px(px(14.0))
                        .py(px(8.0))
                        .gap(px(2.0))
                        .child(
                            text(state.t("URL"))
                                .text_size(px(11.5))
                                .text_color(c_rgb(TEXT_SECONDARY)),
                        )
                        .child(
                            input()
                                .w_full()
                                .h(px(30.0))
                                .bg(c_rgba(0x000000, 0.0))
                                .text_color(c_rgb(TEXT_PRIMARY))
                                .text_size(px(14.0))
                                .label(state.t("URL"))
                                .placeholder("https://...")
                                .placeholder_color(c_rgb(TEXT_MUTED))
                                .value(url_value)
                                .on_change(move |v: &str| url_value.set(v.to_owned()))
                                .on_submit(move |_: &str| submit()),
                        ),
                )
                .child(
                    primary_pill_button(action_label, submit)
                        .min_w(px(96.0))
                        .h(px(38.0))
                        .opacity(move || {
                            if url_value.get().trim().is_empty() {
                                0.45_f32
                            } else {
                                1.0_f32
                            }
                        }),
                ),
        )
}
