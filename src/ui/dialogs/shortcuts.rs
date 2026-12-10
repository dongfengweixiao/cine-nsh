//! Keyboard Shortcuts modal dialog with live search, keycap badges, and category pills.

use nsh_core::prelude::*;

use crate::{
    config::fold_search_text,
    shortcuts::SHORTCUT_SECTIONS,
    state::CineState,
    ui::{
        components::{
            boxed_card, dialog_card, empty_state, modal_close_button, search_input_box,
            titled_card_group,
        },
        theme::{TEXT_MUTED, TEXT_PRIMARY, c_rgb, c_rgba, card_divider},
    },
};

fn render_chord_badges(chords: &'static [&'static [&'static str]]) -> View {
    let mut outer = view()
        .flex()
        .flex_row()
        .items_center()
        .gap(px(6.0));
    for (ci, chord) in chords.iter().enumerate() {
        if ci > 0 {
            outer = outer.child(
                text("/")
                    .text_size(px(11.0))
                    .text_color(c_rgb(TEXT_MUTED)),
            );
        }
        let mut group = view().flex().flex_row().items_center().gap(px(3.0));
        for key in *chord {
            group = group.child(
                view()
                    .px(px(7.0))
                    .py(px(3.0))
                    .rounded_md()
                    .bg(c_rgba(0xFFFFFF, 0.10))
                    .border_1()
                    .border_color(c_rgba(0xFFFFFF, 0.12))
                    .child(
                        text(*key)
                            .text_size(px(11.0))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(c_rgb(TEXT_PRIMARY)),
                    ),
            );
        }
        outer = outer.child(group);
    }
    outer
}

pub(super) fn shortcuts_dialog(state: CineState) -> View {
    dialog_card(540.0, 580.0)
        .h(move || px((window().height.0 - 48.0).clamp(280.0, 580.0)))
        // Header with integrated search entry + close button
        .child(
            view()
                .w_full()
                .px(px(14.0))
                .pt(px(10.0))
                .pb(px(10.0))
                .flex()
                .flex_row()
                .items_center()
                .justify_between()
                .gap(px(10.0))
                .child(view().w(px(30.0)))
                .child(
                    search_input_box(
                        state.shortcuts_search,
                        state.t("Search shortcuts"),
                        state.t("Search shortcuts"),
                        None,
                        396.0,
                        0.22,
                    )
                    .flex_1(),
                )
                .child(modal_close_button(state)),
        )
        .child(
            scroll().flex_1().child(dynamic(move || {
                let query = fold_search_text(state.shortcuts_search.get().trim());
                let active_sec = state.shortcuts_section.get();
                let mut content = view()
                    .w_full()
                    .px(px(16.0))
                    .pb(px(18.0))
                    .flex()
                    .flex_col()
                    .gap(px(16.0));

                if query.is_empty() {
                    let mut pills = view()
                        .w_full()
                        .pt(px(2.0))
                        .pb(px(4.0))
                        .flex()
                        .flex_row()
                        .flex_wrap()
                        .items_center()
                        .justify_center()
                        .gap(px(8.0));
                    for sec in SHORTCUT_SECTIONS {
                        let sec_title = sec.title;
                        let is_selected = active_sec == Some(sec_title);
                        pills = pills.child(
                            view()
                                .px(px(13.0))
                                .py(px(6.0))
                                .rounded_full()
                                .bg(if is_selected {
                                    c_rgba(0xFFFFFF, 0.22)
                                } else {
                                    c_rgba(0xFFFFFF, 0.08)
                                })
                                .hover(|s| s.bg(c_rgba(0xFFFFFF, 0.16)))
                                .cursor_pointer()
                                .role(AccessibilityRole::Button)
                                .label(state.t(sec_title))
                                .on_press(move |_: &PressEvent| {
                                    state.shortcuts_section.update(|cur| {
                                        if *cur == Some(sec_title) {
                                            *cur = None;
                                        } else {
                                            *cur = Some(sec_title);
                                        }
                                    });
                                })
                                .child(
                                    text(state.t(sec_title))
                                        .text_size(px(12.5))
                                        .font_weight(FontWeight::BOLD)
                                        .text_color(c_rgb(TEXT_PRIMARY)),
                                ),
                        );
                    }
                    content = content.child(pills);
                }

                let mut any_match = false;

                for sec in SHORTCUT_SECTIONS {
                    if query.is_empty()
                        && let Some(sel) = active_sec
                        && sel != sec.title
                    {
                        continue;
                    }
                    let matching_items: Vec<_> = sec
                        .items
                        .iter()
                        .filter(|item| {
                            if query.is_empty() {
                                return true;
                            }
                            let localized = fold_search_text(&state.t(item.title));
                            let raw = fold_search_text(item.title);
                            localized.contains(&query) || raw.contains(&query)
                        })
                        .collect();

                    if matching_items.is_empty() {
                        continue;
                    }
                    any_match = true;

                    let mut card = boxed_card();
                    let count = matching_items.len();
                    for (idx, item) in matching_items.into_iter().enumerate() {
                        card = card.child(
                            view()
                                .w_full()
                                .min_h(px(42.0))
                                .px(px(14.0))
                                .py(px(8.0))
                                .flex()
                                .flex_row()
                                .items_center()
                                .justify_between()
                                .gap(px(12.0))
                                .child(
                                    text(state.t(item.title))
                                        .text_size(px(13.5))
                                        .text_color(c_rgb(TEXT_PRIMARY)),
                                )
                                .child(render_chord_badges(item.chords)),
                        );
                        if idx + 1 < count {
                            card = card.child(card_divider());
                        }
                    }

                    content = content.child(titled_card_group(state.t(sec.title), card));
                }

                if !any_match {
                    return empty_state(None, Some(state.t("No Results Found")), 48.0)
                        .into_element();
                }

                content.into_element()
            })),
        )
}
