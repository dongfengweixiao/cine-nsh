//! Watch History modal dialog with per-day grouping, contextual actions, and clear confirmation.

use nsh_core::prelude::*;

use crate::{
    config::{display_title_for_entry, is_local_path},
    state::CineState,
    ui::{
        components::{
            boxed_card, circular_icon_button, context_action_chip, dialog_card, empty_state,
            modal_header_with_left, secondary_pill_button, titled_card_group,
        },
        icons::{Icon, icon_colored},
        theme::{
            ADW_CARD_BG, DESTRUCTIVE, DESTRUCTIVE_HOVER, TEXT_PRIMARY, TEXT_SECONDARY, c_rgb,
            c_rgba, card_divider, drop_shadow,
        },
    },
};

pub(super) fn history_dialog(state: CineState) -> View {
    let clear_btn = view()
        .w(px(30.0))
        .h(px(30.0))
        .rounded_full()
        .bg(c_rgba(0xFFFFFF, 0.0))
        .hover(|s| s.bg(c_rgba(DESTRUCTIVE, 0.22)))
        .opacity(move || {
            if state.history_groups.get().is_empty() {
                0.35_f32
            } else {
                1.0_f32
            }
        })
        .flex()
        .items_center()
        .justify_center()
        .cursor_pointer()
        .role(AccessibilityRole::Button)
        .label(state.t("Clear All"))
        .on_press(move |_: &PressEvent| {
            if !state.history_groups.get_untracked().is_empty() {
                state.history_clear_confirm.set(true);
            }
        })
        .child(icon_colored(Icon::ClearAll, 16.0, "#ff7b63"));

    dialog_card(514.0, 560.0)
        .h(move || px((window().height.0 - 48.0).clamp(260.0, 560.0)))
        .child(modal_header_with_left(
            state.t("Watch History"),
            Some(clear_btn),
            state,
        ))
        .child(
            scroll().flex_1().child(
                view()
                    .w_full()
                    .px(px(16.0))
                    .pt(px(4.0))
                    .pb(px(18.0))
                    .flex()
                    .flex_col()
                    .gap(px(16.0))
                    .child(dynamic(move || {
                        let groups = state.history_groups.get();
                        let show_all = state.history_show_all.get();
                        let open_hist_menu = state.history_row_menu.get();
                        if groups.is_empty() {
                            return empty_state(Some((Icon::History, 48.0)), None, 72.0)
                                .into_element();
                        }

                        let mut col = view().w_full().flex().flex_col().gap(px(16.0));
                        let mut rendered = 0usize;
                        let limit = if show_all { usize::MAX } else { 100 };
                        let total_entries: usize = groups.iter().map(|g| g.entries.len()).sum();

                        for g in groups {
                            if rendered >= limit {
                                break;
                            }
                            let mut card = boxed_card();
                            let group_entries_len = g.entries.len();
                            let mut group_added = 0usize;

                            for entry in g.entries {
                                if rendered >= limit {
                                    break;
                                }
                                rendered += 1;
                                group_added += 1;
                                let title = display_title_for_entry(
                                    &entry.path,
                                    entry.title.as_deref(),
                                );
                                let play_path = entry.path.clone();
                                let rm_path = entry.path.clone();
                                let rm_path_ctx = entry.path.clone();
                                let rm_time = entry.time;
                                let reveal_p = entry.path.clone();
                                let row_key = (entry.path.clone(), entry.time);
                                let row_key_ctx = row_key.clone();
                                let ctx_open = open_hist_menu.as_ref() == Some(&row_key);
                                let local = is_local_path(&entry.path);

                                let row = view()
                                    .w_full()
                                    .min_h(px(46.0))
                                    .px(px(14.0))
                                    .py(px(8.0))
                                    .hover(|s| s.bg(c_rgba(0xFFFFFF, 0.06)))
                                    .flex()
                                    .flex_row()
                                    .items_center()
                                    .justify_between()
                                    .gap(px(8.0))
                                    .on_context_menu(move |_: &ContextMenuEvent| {
                                        state.history_row_menu.update(|cur| {
                                            if cur.as_ref() == Some(&row_key_ctx) {
                                                *cur = None;
                                            } else {
                                                *cur = Some(row_key_ctx.clone());
                                            }
                                        });
                                    })
                                    .child(
                                        view()
                                            .flex_1()
                                            .overflow_hidden()
                                            .cursor_pointer()
                                            .on_press(move |_: &PressEvent| {
                                                state.history_row_menu.set(None);
                                                state.load_single(&play_path, false);
                                                state.close_modal();
                                            })
                                            .child(
                                                text(title)
                                                    .text_size(px(13.5))
                                                    .text_color(c_rgb(TEXT_PRIMARY))
                                                    .truncate(),
                                            ),
                                    )
                                    .child(
                                        circular_icon_button(
                                            Icon::Trash,
                                            14.0,
                                            28.0,
                                            0.0,
                                            state.t("Remove from History"),
                                            move || {
                                                state.history_row_menu.set(None);
                                                state.remove_history_item(&rm_path, rm_time);
                                            },
                                        )
                                        .opacity(0.60)
                                        .hover(|s| s.opacity(1.0).bg(c_rgba(0xFFFFFF, 0.14))),
                                    );

                                card = card.child(row);
                                if ctx_open {
                                    let mut ctx_bar = view()
                                        .w_full()
                                        .px(px(14.0))
                                        .py(px(6.0))
                                        .bg(c_rgba(0x1B1C22, 0.96))
                                        .flex()
                                        .flex_row()
                                        .items_center()
                                        .justify_end()
                                        .gap(px(6.0))
                                        .on_press(|_: &PressEvent| {});
                                    if local {
                                        ctx_bar = ctx_bar.child(context_action_chip(
                                            state.t("Open Item Location"),
                                            false,
                                            move || {
                                                state.history_row_menu.set(None);
                                                state.reveal_file(reveal_p.clone());
                                            },
                                        ));
                                    }
                                    ctx_bar = ctx_bar.child(context_action_chip(
                                        state.t("Remove from History"),
                                        true,
                                        move || {
                                            state.history_row_menu.set(None);
                                            state.remove_history_item(&rm_path_ctx, rm_time);
                                        },
                                    ));
                                    card = card.child(ctx_bar);
                                }
                                if group_added < group_entries_len && rendered < limit {
                                    card = card.child(card_divider());
                                }
                            }

                            col = col.child(titled_card_group(g.display_date, card));
                        }

                        if !show_all && total_entries > 100 {
                            let remaining = total_entries - 100;
                            let load_label = format!("{} (+{remaining})", state.t("Load All"));
                            col = col.child(
                                view()
                                    .w_full()
                                    .flex()
                                    .justify_center()
                                    .pt(px(6.0))
                                    .child(secondary_pill_button(load_label, move || {
                                        state.history_show_all.set(true);
                                    })),
                            );
                        }

                        col.into_element()
                    })),
            ),
        )
        // Confirmation alert overlay ("Clear Watch History?")
        .child(when(
            move || state.history_clear_confirm.get(),
            move || {
                view()
                    .absolute()
                    .inset_0()
                    .z_index(30)
                    .bg(c_rgba(0x000000, 0.72))
                    .flex()
                    .items_center()
                    .justify_center()
                    .p(px(24.0))
                    .on_press(move |_: &PressEvent| state.history_clear_confirm.set(false))
                    .child(
                        view()
                            .w_full()
                            .max_w(px(340.0))
                            .p(px(20.0))
                            .rounded_2xl()
                            .bg(c_rgb(ADW_CARD_BG))
                            .border_1()
                            .border_color(c_rgba(0xFFFFFF, 0.12))
                            .shadow(drop_shadow(c_rgba(0x000000, 0.60), 20.0, 6.0))
                            .flex()
                            .flex_col()
                            .items_center()
                            .gap(px(12.0))
                            .on_press(|_: &PressEvent| {})
                            .child(
                                text(state.t("Clear Watch History?"))
                                    .text_size(px(16.0))
                                    .font_weight(FontWeight::BOLD)
                                    .text_color(c_rgb(TEXT_PRIMARY)),
                            )
                            .child(
                                text(state.t(
                                    "All previously watched items will be permanently removed.",
                                ))
                                .text_size(px(13.0))
                                .text_color(c_rgb(TEXT_SECONDARY)),
                            )
                            .child(
                                view()
                                    .w_full()
                                    .pt(px(6.0))
                                    .flex()
                                    .flex_row()
                                    .gap(px(10.0))
                                    .child(
                                        secondary_pill_button(state.t("Cancel"), move || {
                                            state.history_clear_confirm.set(false);
                                        })
                                        .flex_1(),
                                    )
                                    .child(
                                        view()
                                            .flex_1()
                                            .h(px(40.0))
                                            .rounded_full()
                                            .bg(c_rgb(DESTRUCTIVE))
                                            .hover(|s| s.bg(c_rgb(DESTRUCTIVE_HOVER)))
                                            .flex()
                                            .items_center()
                                            .justify_center()
                                            .cursor_pointer()
                                            .role(AccessibilityRole::Button)
                                            .label(state.t("Clear All"))
                                            .on_press(move |_: &PressEvent| {
                                                state.history_clear_confirm.set(false);
                                                state.clear_all_history();
                                            })
                                            .child(
                                                text(state.t("Clear All"))
                                                    .text_size(px(13.5))
                                                    .font_weight(FontWeight::BOLD)
                                                    .text_color(c_rgb(0xFFFFFF)),
                                            ),
                                    ),
                            ),
                    )
            },
        ))
}
