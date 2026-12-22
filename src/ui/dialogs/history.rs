//! Watch History modal dialog with virtualized `list()`, per-day headers, contextual actions,
//! and `nsh-longbridge::AlertDialog` clear confirmation.

use nsh_core::prelude::*;
use nsh_longbridge::{
    AlertDialogEvent, ButtonVariant, alert_dialog, alert_dialog_action, alert_dialog_cancel,
    alert_dialog_content, alert_dialog_description, alert_dialog_footer, alert_dialog_header,
    alert_dialog_title, button as lb_button,
};

use crate::{
    config::{WatchHistoryEntry, display_title_for_entry, is_local_path},
    state::CineState,
    ui::{
        components::{
            circular_icon_button, context_action_chip, dialog_card, empty_state,
            modal_header_with_left,
        },
        icons::{Icon, icon_colored},
        theme::{ADW_CARD_BG, DESTRUCTIVE, TEXT_PRIMARY, c_rgb, c_rgba},
    },
};

#[derive(Debug, Clone, PartialEq)]
enum HistoryRow {
    Header { day_key: String, display_date: String },
    Entry(WatchHistoryEntry),
}

pub(super) fn history_dialog(state: CineState) -> View {
    let flat_rows = computed(move || {
        let groups = state.history_groups.get();
        let mut rows = Vec::new();
        for g in groups {
            rows.push(HistoryRow::Header {
                day_key: g.day_key,
                display_date: g.display_date,
            });
            for entry in g.entries {
                rows.push(HistoryRow::Entry(entry));
            }
        }
        rows
    });

    let clear_btn = lb_button()
        .variant(ButtonVariant::Ghost)
        .icon_only(true)
        .accessibility_label(Some(SharedString::from(state.t("Clear All"))))
        .disabled(move || state.history_groups.with(Vec::is_empty))
        .w(px(30.0))
        .h(px(30.0))
        .rounded_full()
        .hover(|s| s.bg(c_rgba(DESTRUCTIVE, 0.22)))
        .on_press(move |_: &_| {
            state.history_clear_confirm.set(true);
        })
        .child(icon_colored(Icon::ClearAll, 16.0, "#ff7b63"))
        .into_element();

    dialog_card(514.0, 560.0)
        .h(move || px((window().height.0 - 48.0).clamp(260.0, 560.0)))
        .child(modal_header_with_left(
            state.t("Watch History"),
            Some(clear_btn),
            state,
        ))
        .child(
            list(
                move || flat_rows.with(Vec::len),
                move |at| history_virtual_row(state, flat_rows, at),
            )
            .flex_1()
            .w_full()
            .min_h(px(0.0))
            .estimated_item_size(px(46.0))
            .content_padding_x(px(16.0))
            .content_padding_top(px(4.0))
            .content_padding_bottom(px(18.0))
            .row_gap(px(4.0))
            .key_at(move |i| {
                flat_rows.with(|rows| match rows.get(i) {
                    Some(HistoryRow::Header { day_key, .. }) => (0u8, day_key.clone(), 0i64),
                    Some(HistoryRow::Entry(e)) => (1u8, e.path.clone(), e.time),
                    None => (2u8, String::new(), 0i64),
                })
            })
            .empty(empty_state(Some((Icon::History, 48.0)), None, 72.0)),
        )
        // Semantic AlertDialog confirmation ("Clear Watch History?")
        .child(
            alert_dialog()
                .open(move || Some(state.history_clear_confirm.get()))
                .on_open_change(move |e: &AlertDialogEvent| {
                    if let AlertDialogEvent::OpenChange(next, _) = e {
                        state.history_clear_confirm.set(*next);
                    }
                })
                .child(
                    alert_dialog_content()
                        .child(
                            alert_dialog_header()
                                .child(alert_dialog_title().child(state.t("Clear Watch History?")))
                                .child(alert_dialog_description().child(state.t(
                                    "All previously watched items will be permanently removed.",
                                ))),
                        )
                        .child(
                            alert_dialog_footer()
                                .child(alert_dialog_cancel().child(state.t("Cancel")))
                                .child(
                                    alert_dialog_action()
                                        .variant(ButtonVariant::Destructive)
                                        .on_press(move |_: &_| {
                                            state.history_clear_confirm.set(false);
                                            state.clear_all_history();
                                        })
                                        .child(state.t("Clear All")),
                                ),
                        ),
                ),
        )
}

fn history_virtual_row(
    state: CineState,
    flat_rows: Memo<Vec<HistoryRow>>,
    at: Position,
) -> AnyElement {
    dynamic(move || {
        let row = flat_rows.with(|rows| rows.get(at.index()).cloned());
        match row {
            None => view().into_element(),
            Some(HistoryRow::Header { display_date, .. }) => view()
                .w_full()
                .pt(px(10.0))
                .pb(px(2.0))
                .child(
                    text(display_date)
                        .text_size(px(13.0))
                        .font_weight(FontWeight::BOLD)
                        .text_color(c_rgb(TEXT_PRIMARY))
                        .role(AccessibilityRole::Header),
                )
                .into_element(),
            Some(HistoryRow::Entry(entry)) => {
                let title = display_title_for_entry(&entry.path, entry.title.as_deref());
                let play_path = entry.path.clone();
                let rm_path = entry.path.clone();
                let rm_path_ctx = entry.path.clone();
                let rm_time = entry.time;
                let reveal_p = entry.path.clone();
                let row_key = (entry.path.clone(), entry.time);
                let row_key_ctx = row_key.clone();
                let local = is_local_path(&entry.path);
                let ctx_open = move || state.history_row_menu.get().as_ref() == Some(&row_key);

                view()
                    .w_full()
                    .rounded_xl()
                    .bg(c_rgb(ADW_CARD_BG))
                    .border_1()
                    .border_color(c_rgba(0xFFFFFF, 0.06))
                    .overflow_hidden()
                    .flex()
                    .flex_col()
                    .child(
                        view()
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
                            ),
                    )
                    .child(when(ctx_open, move || {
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
                            let rp = reveal_p.clone();
                            ctx_bar = ctx_bar.child(context_action_chip(
                                state.t("Open Item Location"),
                                false,
                                move || {
                                    state.history_row_menu.set(None);
                                    state.reveal_file(rp.clone());
                                },
                            ));
                        }
                        let rmc = rm_path_ctx.clone();
                        ctx_bar.child(context_action_chip(
                            state.t("Remove from History"),
                            true,
                            move || {
                                state.history_row_menu.set(None);
                                state.remove_history_item(&rmc, rm_time);
                            },
                        ))
                    }))
                    .into_element()
            }
        }
    })
}
