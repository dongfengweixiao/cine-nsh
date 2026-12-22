//! Playlist Bottom Sheet modal with virtualized `list()`, live search, drag reorder,
//! add dropdown, and contextual item actions.

use nsh_core::prelude::*;
use nsh_longbridge::{
    DropdownMenuEvent, Size, dropdown_menu, dropdown_menu_item, dropdown_menu_shortcut, spinner,
};

use crate::{
    config::{PlaylistItemKind, fold_search_text, is_local_path},
    state::{ActiveModal, CineState, PlaylistItem},
    ui::{
        components::{
            context_action_chip, empty_state, modal_close_button, search_input_box,
            sheet_header_icon_button,
        },
        icons::{Icon, icon, icon_reactive},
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
    // Cached filtered playlist shared between header item count and virtualized list.
    let filtered = computed(move || {
        let items = state.playlist.get();
        let query = state.playlist_search.get();
        filter_playlist_items(&items, &query)
    });

    view()
        .relative()
        .w_full()
        .max_w(px(650.0))
        .h(move || px((window().height.0 - 20.0).max(260.0)))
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
                        .child(
                            dropdown_menu()
                                .open(move || Some(state.playlist_add_menu_open.get()))
                                .on_open_change(move |e: &DropdownMenuEvent| {
                                    if let DropdownMenuEvent::OpenChange(open, _) = e {
                                        if *open {
                                            state.playlist_row_menu.set(None);
                                        }
                                        state.playlist_add_menu_open.set(*open);
                                    }
                                })
                                .trigger(sheet_header_icon_button(
                                    Icon::ListAdd,
                                    state.t("Add"),
                                    move || state.playlist_add_menu_open.get(),
                                    || {},
                                ))
                                .child(
                                    dropdown_menu_item()
                                        .on_select(move || {
                                            state.playlist_add_menu_open.set(false);
                                            state.prompt_open_files(true);
                                        })
                                        .child(state.t("Add Files"))
                                        .child(dropdown_menu_shortcut().child("Ctrl+Shift+O")),
                                )
                                .child(
                                    dropdown_menu_item()
                                        .on_select(move || {
                                            state.playlist_add_menu_open.set(false);
                                            state.prompt_open_folder(true);
                                        })
                                        .child(state.t("Add Folder"))
                                        .child(dropdown_menu_shortcut().child("Ctrl+Shift+I")),
                                )
                                .child(
                                    dropdown_menu_item()
                                        .on_select(move || {
                                            state.playlist_add_menu_open.set(false);
                                            state.open_modal(ActiveModal::OpenUrl { append: true });
                                        })
                                        .child(state.t("Add URL"))
                                        .child(dropdown_menu_shortcut().child("Ctrl+Shift+U")),
                                ),
                        )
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
                                    state.playlist_add_menu_open.set(false);
                                    state.playlist_row_menu.set(None);
                                    state.prompt_save_playlist();
                                },
                            )
                            .disabled(move || state.playlist.with(Vec::is_empty)),
                        )
                        .child(when(
                            move || state.loading.get(),
                            || view().pl(px(4.0)).child(spinner().size(Size::Sm)),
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
                                let count = filtered.with(Vec::len);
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
        // Virtualized playlist list (recycled cells; zero per-render disk I/O)
        .child(
            list(
                move || filtered.with(Vec::len),
                move |at| playlist_virtual_row(state, filtered, at),
            )
            .flex_1()
            .w_full()
            .min_h(px(0.0))
            .estimated_item_size(px(48.0))
            .content_padding_x(px(12.0))
            .content_padding_top(px(10.0))
            .content_padding_bottom(px(22.0))
            .row_gap(px(2.0))
            .key_at(move |i| {
                filtered.with(|items| {
                    items
                        .get(i)
                        .map(|it| (it.index, it.filename.clone()))
                        .unwrap_or_default()
                })
            })
            .empty(dynamic(move || {
                let total = state.playlist.with(Vec::len);
                empty_state(
                    None,
                    Some(state.t(if total == 0 {
                        "Playlist is empty"
                    } else {
                        "No Results Found"
                    })),
                    64.0,
                )
                .into_element()
            })),
        )
}

fn playlist_virtual_row(
    state: CineState,
    filtered: Memo<Vec<PlaylistItem>>,
    at: Position,
) -> View {
    let current_item = move || filtered.with(|items| items.get(at.index()).cloned());
    let current_item_untracked = move || {
        let pos = at.index();
        filtered.with_untracked(|items| items.get(pos).cloned())
    };
    let is_row_menu_open = move || {
        let open = state.playlist_row_menu.get();
        current_item().is_some_and(|it| open == Some(it.index))
    };

    view()
        .w_full()
        .rounded_lg()
        .overflow_hidden()
        .flex()
        .flex_col()
        .child(
            view()
                .w_full()
                .min_h(px(46.0))
                .px(px(14.0))
                .py(px(8.0))
                .bg(move || {
                    if current_item().is_some_and(|it| it.playing) {
                        c_rgba(0x52525E, 0.72)
                    } else {
                        c_rgba(0x3C3C3E, 0.56)
                    }
                })
                .hover(|s| s.bg(c_rgba(0x5A5A64, 0.78)))
                .active(|s| s.bg(c_rgba(0x666672, 0.84)))
                .opacity(move || {
                    let drag_from = state.playlist_drag_from.get();
                    if current_item().is_some_and(|it| drag_from == Some(it.index)) {
                        0.55_f32
                    } else {
                        1.0_f32
                    }
                })
                .style_when(
                    move || {
                        let from = state.playlist_drag_from.get();
                        let over = state.playlist_drag_over.get();
                        current_item().is_some_and(|it| {
                            from.is_some() && from != Some(it.index) && over == Some(it.index)
                        })
                    },
                    |s| s.border_t(px(2.0)).border_t_color(c_rgb(ACCENT)),
                )
                .flex()
                .flex_row()
                .items_center()
                .gap(px(12.0))
                .cursor_pointer()
                .on_press_down(move |_: &PressEvent| {
                    if let Some(it) = current_item_untracked() {
                        state.playlist_drag_from.set(Some(it.index));
                        state.playlist_drag_over.set(Some(it.index));
                    }
                })
                .on_mouse_enter(move |_: &MouseEvent| {
                    if state.playlist_drag_from.get_untracked().is_some()
                        && let Some(it) = current_item_untracked()
                    {
                        state.playlist_drag_over.set(Some(it.index));
                    }
                })
                .on_mouse_up(move |_: &MouseEvent| {
                    let from = state.playlist_drag_from.get_untracked();
                    state.playlist_drag_from.set(None);
                    state.playlist_drag_over.set(None);
                    if let (Some(src), Some(it)) = (from, current_item_untracked())
                        && src != it.index
                    {
                        state.playlist_move_to_slot(src, it.index);
                    }
                })
                .on_press(move |_: &PressEvent| {
                    state.playlist_add_menu_open.set(false);
                    state.playlist_row_menu.set(None);
                    state.playlist_drag_from.set(None);
                    state.playlist_drag_over.set(None);
                    if let Some(it) = current_item_untracked() {
                        state.playlist_play(it.index);
                    }
                })
                .on_context_menu(move |_: &ContextMenuEvent| {
                    state.playlist_add_menu_open.set(false);
                    state.playlist_drag_from.set(None);
                    state.playlist_drag_over.set(None);
                    if let Some(it) = current_item_untracked() {
                        state.playlist_row_menu.set(Some(it.index));
                    }
                })
                .child(
                    icon_reactive(
                        move || {
                            current_item()
                                .map(|it| playlist_item_icon(it.kind).0)
                                .unwrap_or(Icon::Multimedia)
                        },
                        16.0,
                    )
                    .opacity(move || {
                        current_item()
                            .map(|it| playlist_item_icon(it.kind).1)
                            .unwrap_or(1.0_f32)
                    }),
                )
                .child(
                    view()
                        .flex_1()
                        .flex()
                        .flex_col()
                        .overflow_hidden()
                        .child(
                            text(move || {
                                current_item().map(|it| it.title).unwrap_or_default()
                            })
                            .text_size(px(13.5))
                            .style_when(
                                move || current_item().is_some_and(|it| it.playing),
                                |s| s.font_weight(FontWeight::SEMIBOLD),
                            )
                            .text_color(c_rgb(TEXT_PRIMARY))
                            .opacity(move || {
                                current_item()
                                    .map(|it| playlist_item_icon(it.kind).1)
                                    .unwrap_or(1.0_f32)
                            })
                            .truncate(),
                        ),
                )
                .child(
                    view()
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap(px(4.0))
                        .child(
                            view()
                                .w(px(24.0))
                                .h(px(24.0))
                                .rounded_full()
                                .opacity(move || if is_row_menu_open() { 1.0_f32 } else { 0.0_f32 })
                                .bg(move || {
                                    if is_row_menu_open() {
                                        c_rgba(0xFFFFFF, 0.18)
                                    } else {
                                        c_rgba(0xFFFFFF, 0.0)
                                    }
                                })
                                .hover(|s| s.opacity(1.0).bg(c_rgba(0xFFFFFF, 0.16)))
                                .flex()
                                .items_center()
                                .justify_center()
                                .cursor_pointer()
                                .role(AccessibilityRole::Button)
                                .label(move || {
                                    let title =
                                        current_item().map(|it| it.title).unwrap_or_default();
                                    format!("{}: {title}", state.t("Item Actions"))
                                })
                                .on_press_down(|_: &PressEvent| {})
                                .on_press(move |_: &PressEvent| {
                                    state.playlist_add_menu_open.set(false);
                                    if let Some(it) = current_item_untracked() {
                                        let idx = it.index;
                                        state.playlist_row_menu.update(|cur| {
                                            if *cur == Some(idx) {
                                                *cur = None;
                                            } else {
                                                *cur = Some(idx);
                                            }
                                        });
                                    }
                                })
                                .child(icon(Icon::Ellipsis, 14.0)),
                        )
                        .child(when(
                            move || current_item().is_some_and(|it| it.playing),
                            || icon(Icon::Play, 14.0),
                        )),
                ),
        )
        .child(when(is_row_menu_open, move || {
            let Some(it) = current_item_untracked() else {
                return view();
            };
            let idx = it.index;
            let total = state.playlist.with_untracked(Vec::len);
            let is_local = is_local_path(&it.filename);
            let path_clone = it.filename;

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
            ctx_bar.child(context_action_chip(
                state.t("Remove from Playlist"),
                true,
                move || state.playlist_remove(idx),
            ))
        }))
}
