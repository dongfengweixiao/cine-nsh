//! Playlist Bottom Sheet modal with live search, drag reorder, add dropdown, and item actions.

use nsh_core::prelude::*;

use crate::{
    config::{PlaylistItemKind, classify_playlist_item, fold_search_text, is_local_path},
    state::{ActiveModal, CineState, PlaylistItem},
    ui::{
        components::{
            context_action_chip, empty_state, menu_action_row, modal_close_button, popover_card,
            search_input_box, sheet_header_icon_button,
        },
        icons::{Icon, icon},
        theme::{ACCENT, TEXT_PRIMARY, TEXT_SECONDARY, c_rgb, c_rgba, drop_shadow, separator_line},
    },
};

fn filter_playlist_items(items: &[PlaylistItem], raw_query: &str) -> Vec<PlaylistItem> {
    let query = fold_search_text(raw_query.trim());
    if query.is_empty() {
        return items.to_vec();
    }
    items
        .iter()
        .filter(|it| {
            fold_search_text(&it.title).contains(&query)
                || fold_search_text(&it.filename).contains(&query)
        })
        .cloned()
        .collect()
}

fn playlist_item_icon(kind: PlaylistItemKind) -> (Icon, f32) {
    match kind {
        PlaylistItemKind::Directory { empty } => (Icon::Folder, if empty { 0.5 } else { 1.0 }),
        PlaylistItemKind::Video => (Icon::VideoGeneric, 1.0),
        PlaylistItemKind::Audio => (Icon::AudioGeneric, 1.0),
        PlaylistItemKind::Playlist => (Icon::PlaylistM3u, 1.0),
        PlaylistItemKind::Image => (Icon::ImageGeneric, 1.0),
        PlaylistItemKind::Iso => (Icon::Iso, 1.0),
        PlaylistItemKind::Url => (Icon::Globe, 1.0),
        PlaylistItemKind::Missing => (Icon::Warning, 1.0),
        PlaylistItemKind::Multimedia => (Icon::Multimedia, 1.0),
    }
}

pub(super) fn playlist_sheet(state: CineState) -> View {
    view()
        .relative()
        .w_full()
        .max_w(px(650.0))
        .h_full()
        .rounded_t(px(16.0))
        .bg(c_rgba(0x050506, 0.94))
        .border_t_1()
        .border_l_1()
        .border_r_1()
        .border_color(c_rgba(0xFFFFFF, 0.13))
        .shadow(drop_shadow(c_rgba(0x000000, 0.60), 24.0, -4.0))
        .overflow_hidden()
        .flex()
        .flex_col()
        // HeaderBar: [Add, Search, Save, Spinner]   [Playlist / N items]   [Close]
        .child(
            view()
                .w_full()
                .h(px(54.0))
                .px(px(12.0))
                .flex()
                .flex_row()
                .items_center()
                .justify_between()
                .gap(px(8.0))
                .child(
                    view()
                        .w(px(136.0))
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap(px(4.0))
                        .child(sheet_header_icon_button(
                            Icon::ListAdd,
                            state.t("Add"),
                            move || state.playlist_add_menu_open.get(),
                            move || {
                                state.playlist_row_menu.set(None);
                                state.playlist_add_menu_open.update(|v| *v = !*v);
                            },
                        ))
                        .child(sheet_header_icon_button(
                            Icon::Search,
                            state.t("Search"),
                            move || state.playlist_search_open.get(),
                            move || state.toggle_playlist_search(),
                        ))
                        .child(
                            sheet_header_icon_button(
                                Icon::Save,
                                state.t("Save Playlist"),
                                false,
                                move || {
                                    if !state.playlist.get_untracked().is_empty() {
                                        state.playlist_add_menu_open.set(false);
                                        state.playlist_row_menu.set(None);
                                        state.prompt_save_playlist();
                                    }
                                },
                            )
                            .opacity(move || {
                                if state.playlist.get().is_empty() {
                                    0.38_f32
                                } else {
                                    1.0_f32
                                }
                            }),
                        )
                        .child(when(
                            move || state.loading.get(),
                            || view().pl(px(4.0)).child(icon(Icon::Spinner, 16.0)),
                        )),
                )
                .child(
                    view()
                        .flex_1()
                        .flex()
                        .flex_col()
                        .items_center()
                        .justify_center()
                        .gap(px(1.0))
                        .child(
                            text(move || state.t("Playlist"))
                                .text_size(px(15.0))
                                .font_weight(FontWeight::BOLD)
                                .text_color(c_rgb(TEXT_PRIMARY)),
                        )
                        .child(
                            text(move || {
                                let items = state.playlist.get();
                                let query = state.playlist_search.get();
                                let count = if query.trim().is_empty() {
                                    items.len()
                                } else {
                                    filter_playlist_items(&items, &query).len()
                                };
                                state.tn_count("{n} item", "{n} items", count)
                            })
                            .text_size(px(11.0))
                            .text_color(c_rgb(TEXT_SECONDARY)),
                        ),
                )
                .child(
                    view()
                        .w(px(136.0))
                        .flex()
                        .flex_row()
                        .items_center()
                        .justify_end()
                        .child(modal_close_button(state)),
                ),
        )
        // Collapsible SearchBar (toggled via Search button or Ctrl+F)
        .child(when(
            move || state.playlist_search_open.get(),
            move || {
                view()
                    .w_full()
                    .px(px(16.0))
                    .pb(px(10.0))
                    .flex()
                    .flex_row()
                    .items_center()
                    .justify_center()
                    .child(search_input_box(
                        state.playlist_search,
                        state.t("Search playlist"),
                        format!("{}…", state.t("Search")),
                        Some(state.t("Clear Search")),
                        360.0,
                        0.14,
                    ))
            },
        ))
        .child(separator_line())
        // Scrollable Adwaita boxed card list
        .child(
            scroll().flex_1().child(
                view()
                    .w_full()
                    .px(px(12.0))
                    .pt(px(10.0))
                    .pb(px(22.0))
                    .flex()
                    .flex_col()
                    .child(dynamic(move || {
                        let all_items = state.playlist.get();
                        let total = all_items.len();
                        let query = state.playlist_search.get();
                        let filtered = filter_playlist_items(&all_items, &query);
                        let open_row_menu = state.playlist_row_menu.get();

                        if filtered.is_empty() {
                            return empty_state(
                                None,
                                Some(state.t(if total == 0 {
                                    "Playlist is empty"
                                } else {
                                    "No Results Found"
                                })),
                                64.0,
                            )
                            .into_element();
                        }

                        let shown_len = filtered.len();
                        let mut card_list = view()
                            .w_full()
                            .rounded_xl()
                            .overflow_hidden()
                            .border_1()
                            .border_color(c_rgba(0x000000, 0.50))
                            .flex()
                            .flex_col();

                        for (pos_in_list, item) in filtered.into_iter().enumerate() {
                            let idx = item.index;
                            let is_playing = item.playing;
                            let is_last = pos_in_list + 1 == shown_len;
                            let is_local = is_local_path(&item.filename);
                            let kind = classify_playlist_item(&item.filename);
                            let (kind_icon, kind_opacity) = playlist_item_icon(kind);
                            let path_clone = item.filename.clone();
                            let row_actions_label =
                                format!("{}: {}", state.t("Item Actions"), item.title);
                            let row_menu_open = open_row_menu == Some(idx);

                            let base_bg = if is_playing {
                                c_rgba(0x52525E, 0.72)
                            } else {
                                c_rgba(0x3C3C3E, 0.56)
                            };

                            let mut row = view()
                                .w_full()
                                .min_h(px(46.0))
                                .px(px(14.0))
                                .py(px(8.0))
                                .bg(base_bg)
                                .hover(|s| s.bg(c_rgba(0x5A5A64, 0.78)))
                                .active(|s| s.bg(c_rgba(0x666672, 0.84)))
                                .opacity(move || {
                                    if state.playlist_drag_from.get() == Some(idx) {
                                        0.55_f32
                                    } else {
                                        1.0_f32
                                    }
                                })
                                .style_when(
                                    move || {
                                        let from = state.playlist_drag_from.get();
                                        from.is_some()
                                            && from != Some(idx)
                                            && state.playlist_drag_over.get() == Some(idx)
                                    },
                                    |s| s.border_t(px(2.0)).border_t_color(c_rgb(ACCENT)),
                                )
                                .flex()
                                .flex_row()
                                .items_center()
                                .gap(px(12.0))
                                .cursor_pointer()
                                .on_press_down(move |_: &PressEvent| {
                                    state.playlist_drag_from.set(Some(idx));
                                    state.playlist_drag_over.set(Some(idx));
                                })
                                .on_mouse_enter(move |_: &MouseEvent| {
                                    if state.playlist_drag_from.get_untracked().is_some() {
                                        state.playlist_drag_over.set(Some(idx));
                                    }
                                })
                                .on_mouse_up(move |_: &MouseEvent| {
                                    let from = state.playlist_drag_from.get_untracked();
                                    state.playlist_drag_from.set(None);
                                    state.playlist_drag_over.set(None);
                                    if let Some(src) = from
                                        && src != idx
                                    {
                                        state.playlist_move_to_slot(src, idx);
                                    }
                                })
                                .on_press(move |_: &PressEvent| {
                                    state.playlist_add_menu_open.set(false);
                                    state.playlist_row_menu.set(None);
                                    state.playlist_drag_from.set(None);
                                    state.playlist_drag_over.set(None);
                                    state.playlist_play(idx);
                                })
                                .on_context_menu(move |_: &ContextMenuEvent| {
                                    state.playlist_add_menu_open.set(false);
                                    state.playlist_drag_from.set(None);
                                    state.playlist_drag_over.set(None);
                                    state.playlist_row_menu.set(Some(idx));
                                });

                            if !is_last || row_menu_open {
                                row = row.border_b_1().border_color(c_rgba(0x000000, 0.45));
                            }

                            row = row
                                .child(icon(kind_icon, 16.0).opacity(kind_opacity))
                                .child(
                                    view()
                                        .flex_1()
                                        .flex()
                                        .flex_col()
                                        .overflow_hidden()
                                        .child(
                                            text(item.title)
                                                .text_size(px(13.5))
                                                .font_weight(if is_playing {
                                                    FontWeight::SEMIBOLD
                                                } else {
                                                    FontWeight::NORMAL
                                                })
                                                .text_color(c_rgb(TEXT_PRIMARY))
                                                .opacity(kind_opacity)
                                                .truncate(),
                                        ),
                                );

                            let mut trailing = view()
                                .flex()
                                .flex_row()
                                .items_center()
                                .gap(px(4.0))
                                .child(
                                    view()
                                        .w(px(24.0))
                                        .h(px(24.0))
                                        .rounded_full()
                                        .opacity(if row_menu_open { 1.0_f32 } else { 0.0_f32 })
                                        .bg(if row_menu_open {
                                            c_rgba(0xFFFFFF, 0.18)
                                        } else {
                                            c_rgba(0xFFFFFF, 0.0)
                                        })
                                        .hover(|s| s.opacity(1.0).bg(c_rgba(0xFFFFFF, 0.16)))
                                        .flex()
                                        .items_center()
                                        .justify_center()
                                        .cursor_pointer()
                                        .role(AccessibilityRole::Button)
                                        .label(row_actions_label)
                                        .on_press_down(|_: &PressEvent| {})
                                        .on_press(move |_: &PressEvent| {
                                            state.playlist_add_menu_open.set(false);
                                            state.playlist_row_menu.update(|cur| {
                                                if *cur == Some(idx) {
                                                    *cur = None;
                                                } else {
                                                    *cur = Some(idx);
                                                }
                                            });
                                        })
                                        .child(
                                            text("⋯")
                                                .text_size(px(14.0))
                                                .font_weight(FontWeight::BOLD)
                                                .text_color(c_rgb(TEXT_SECONDARY)),
                                        ),
                                );

                            if is_playing {
                                trailing = trailing.child(icon(Icon::Play, 14.0));
                            }

                            row = row.child(trailing);
                            card_list = card_list.child(row);

                            if row_menu_open {
                                let mut ctx_bar = view()
                                    .w_full()
                                    .px(px(14.0))
                                    .py(px(7.0))
                                    .bg(c_rgba(0x1B1C22, 0.96))
                                    .flex()
                                    .flex_row()
                                    .items_center()
                                    .justify_end()
                                    .gap(px(6.0))
                                    .on_press(|_: &PressEvent| {});

                                if !is_last {
                                    ctx_bar = ctx_bar
                                        .border_b_1()
                                        .border_color(c_rgba(0x000000, 0.55));
                                }

                                if idx > 0 {
                                    ctx_bar = ctx_bar.child(context_action_chip(
                                        state.t("Move Up"),
                                        false,
                                        move || state.playlist_move_to_slot(idx, idx - 1),
                                    ));
                                }
                                if idx + 1 < total {
                                    ctx_bar = ctx_bar.child(context_action_chip(
                                        state.t("Move Down"),
                                        false,
                                        move || state.playlist_move_to_slot(idx, idx + 1),
                                    ));
                                }
                                if is_local {
                                    ctx_bar = ctx_bar.child(context_action_chip(
                                        state.t("Open Item Location"),
                                        false,
                                        move || {
                                            state.playlist_row_menu.set(None);
                                            state.reveal_file(path_clone.clone());
                                        },
                                    ));
                                }
                                ctx_bar = ctx_bar.child(context_action_chip(
                                    state.t("Remove from Playlist"),
                                    true,
                                    move || state.playlist_remove(idx),
                                ));

                                card_list = card_list.child(ctx_bar);
                            }
                        }

                        card_list.into_element()
                    })),
            ),
        )
        // Floating Add dropdown popover anchored under the `+` button
        .child(when(
            move || state.playlist_add_menu_open.get(),
            move || {
                view()
                    .absolute()
                    .top(px(50.0))
                    .left(px(12.0))
                    .z_index(20)
                    .child(
                        popover_card(236.0)
                            .child(menu_action_row(
                                state.t("Add Files"),
                                Some("Ctrl+Shift+O"),
                                false,
                                move || {
                                    state.playlist_add_menu_open.set(false);
                                    state.prompt_open_files(true);
                                },
                            ))
                            .child(menu_action_row(
                                state.t("Add Folder"),
                                Some("Ctrl+Shift+I"),
                                false,
                                move || {
                                    state.playlist_add_menu_open.set(false);
                                    state.prompt_open_folder(true);
                                },
                            ))
                            .child(menu_action_row(
                                state.t("Add URL"),
                                Some("Ctrl+Shift+U"),
                                false,
                                move || {
                                    state.playlist_add_menu_open.set(false);
                                    state.open_modal(ActiveModal::OpenUrl { append: true });
                                },
                            )),
                    )
            },
        ))
}
