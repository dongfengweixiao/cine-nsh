//! Open / Add URL modal dialog powered by `nsh-longbridge::Field` + `Input` + `Button`.

use nsh_core::prelude::*;
use nsh_longbridge::{field, field_label, input as lb_input};

use crate::{
    config::normalize_url_input,
    state::CineState,
    ui::components::{dialog_card, modal_header, primary_pill_button},
};

pub(super) fn open_url_dialog(state: CineState, append: bool) -> View {
    let url_value = signal(String::new());
    let title = state.t(if append { "Add URL" } else { "Open URL" });
    let action_label = state.t(if append { "Add" } else { "Open" });

    // Pre-fill from clipboard if it holds a URL with a scheme.
    spawn(async move {
        let clip = clipboard_text().await;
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
                    field()
                        .w_full()
                        .child(field_label().child(state.t("URL")))
                        .child(
                            lb_input()
                                .accessibility_label(Some(SharedString::from(state.t("URL"))))
                                .placeholder(Some(SharedString::from("https://...")))
                                .value(move || Some(SharedString::from(url_value.get())))
                                .on_change(move |v: &String| url_value.set(v.clone()))
                                .on_submit(move |_: &String| submit()),
                        ),
                )
                .child(
                    primary_pill_button(action_label, submit)
                        .min_w(px(96.0))
                        .h(px(38.0))
                        .disabled(move || url_value.get().trim().is_empty()),
                ),
        )
}
