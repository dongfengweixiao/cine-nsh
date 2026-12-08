//! Modal dialogs for Cine: Open URL, Playlist, Watch History, Preferences, Shortcuts, and About.

use nsh_base::{input, switch};
use nsh_core::prelude::*;

use crate::{
    config::{
        PlaylistItemKind, classify_playlist_item, display_title_for_path, is_local_path,
        parent_dir_label,
    },
    shortcuts::SHORTCUT_SECTIONS,
    state::{ActiveModal, CineState, PlaylistItem},
    ui::{
        icons::{Icon, app_logo, icon},
        theme::{
            ACCENT, BG_ELEVATED, BG_SURFACE, DESTRUCTIVE, DESTRUCTIVE_HOVER, TEXT_MUTED,
            TEXT_PRIMARY, TEXT_SECONDARY, c_rgb, c_rgba, menu_action_row, modal_backdrop_bg,
            popover_card, primary_pill_button, secondary_pill_button, separator_line,
        },
    },
};

/// Renders the active modal dialog above the video & OSD layers.
pub fn active_modal_layer(state: CineState) -> AnyElement {
    dynamic(move || match state.active_modal.get() {
        ActiveModal::None => view().into_element(),
        ActiveModal::OpenUrl { append } => {
            modal_shell(state, open_url_dialog(state, append)).into_element()
        }
        ActiveModal::Playlist => bottom_sheet_shell(state, playlist_sheet(state)).into_element(),
        ActiveModal::History => modal_shell(state, history_dialog(state)).into_element(),
        ActiveModal::Preferences => modal_shell(state, preferences_dialog(state)).into_element(),
        ActiveModal::Shortcuts => modal_shell(state, shortcuts_dialog(state)).into_element(),
        ActiveModal::About => modal_shell(state, about_dialog(state)).into_element(),
    })
}

fn modal_shell(state: CineState, card: View) -> View {
    view()
        .absolute()
        .inset_0()
        .z_index(80)
        .bg(modal_backdrop_bg())
        .flex()
        .items_center()
        .justify_center()
        .p(px(24.0))
        .on_press(move |_: &PressEvent| state.close_modal())
        .child(card.on_press(|_: &PressEvent| {}))
}

/// Bottom-sheet modal container matching original Cine's `Adw.Dialog` (`presentation-mode: bottom_sheet`).
fn bottom_sheet_shell(state: CineState, sheet: View) -> View {
    view()
        .absolute()
        .inset_0()
        .z_index(80)
        .bg(modal_backdrop_bg())
        .flex()
        .items_end()
        .justify_center()
        .pt(px(46.0))
        .px(px(16.0))
        .on_press(move |_: &PressEvent| state.close_modal())
        .on_mouse_up(move |_: &MouseEvent| {
            state.playlist_drag_from.set(None);
            state.playlist_drag_over.set(None);
        })
        .child(sheet.on_press(move |_: &PressEvent| {
            state.playlist_add_menu_open.set(false);
            state.playlist_row_menu.set(None);
        }))
}

fn modal_header(title: impl Into<String>, subtitle: Option<String>, state: CineState) -> View {
    let mut title_col = view().flex().flex_col().gap(px(2.0)).child(
        text(title.into())
            .text_size(px(16.0))
            .font_weight(FontWeight::BOLD)
            .text_color(c_rgb(TEXT_PRIMARY)),
    );
    if let Some(sub) = subtitle {
        title_col = title_col.child(
            text(sub)
                .text_size(px(12.0))
                .text_color(c_rgb(TEXT_SECONDARY)),
        );
    }

    view()
        .w_full()
        .px(px(18.0))
        .py(px(14.0))
        .flex()
        .flex_row()
        .items_center()
        .justify_between()
        .child(title_col)
        .child(
            view()
                .w(px(30.0))
                .h(px(30.0))
                .rounded_full()
                .bg(c_rgba(0xFFFFFF, 0.08))
                .hover(|s| s.bg(c_rgba(0xFFFFFF, 0.16)))
                .flex()
                .items_center()
                .justify_center()
                .cursor_pointer()
                .role(AccessibilityRole::Button)
                .label(state.t("Close"))
                .on_press(move |_: &PressEvent| state.close_modal())
                .child(icon(Icon::Close, 14.0)),
        )
}

fn dialog_card(width: f32, max_height: f32) -> View {
    view()
        .w_full()
        .max_w(px(width))
        .max_h(px(max_height))
        .rounded_2xl()
        .bg(c_rgb(BG_SURFACE))
        .border_1()
        .border_color(c_rgba(0xFFFFFF, 0.14))
        .overflow_hidden()
        .flex()
        .flex_col()
}

// --- Open / Add URL Dialog ----------------------------------------------------------------

fn open_url_dialog(state: CineState, append: bool) -> View {
    let url_value = signal(String::new());
    let title = state.t(if append { "Add URL" } else { "Open URL" });
    let action_label = state.t(if append { "Add" } else { "Open" });

    let submit = move || {
        let raw = url_value.get_untracked();
        if !raw.trim().is_empty() {
            state.load_single(&raw, append);
            state.close_modal();
        }
    };

    dialog_card(460.0, 260.0)
        .child(modal_header(title, None, state))
        .child(separator_line())
        .child(
            view()
                .p(px(18.0))
                .flex()
                .flex_col()
                .gap(px(14.0))
                .child(
                    text(state.t(
                        "Enter a video stream URL (HTTP/HTTPS, HLS, YouTube via yt-dlp, or local path):",
                    ))
                    .text_size(px(13.0))
                    .text_color(c_rgb(TEXT_SECONDARY)),
                )
                .child(
                    input()
                        .w_full()
                        .h(px(40.0))
                        .px(px(12.0))
                        .rounded_lg()
                        .bg(c_rgb(BG_ELEVATED))
                        .border_1()
                        .border_color(c_rgba(0xFFFFFF, 0.15))
                        .text_color(c_rgb(TEXT_PRIMARY))
                        .text_size(px(14.0))
                        .placeholder("https://...")
                        .placeholder_color(c_rgb(TEXT_MUTED))
                        .value(url_value)
                        .on_change(move |v: &str| url_value.set(v.to_owned()))
                        .on_submit(move |_: &str| submit()),
                )
                .child(
                    view()
                        .w_full()
                        .flex()
                        .flex_row()
                        .justify_end()
                        .gap(px(10.0))
                        .child(secondary_pill_button(state.t("Cancel"), move || {
                            state.close_modal();
                        }))
                        .child(primary_pill_button(action_label, submit)),
                ),
        )
}

// --- Playlist Bottom Sheet (aligned with original `src/playlist.blp` & `src/playlist.py`) -

fn filter_playlist_items(items: &[PlaylistItem], raw_query: &str) -> Vec<PlaylistItem> {
    let query = raw_query.trim().to_lowercase();
    if query.is_empty() {
        return items.to_vec();
    }
    items
        .iter()
        .filter(|it| {
            it.title.to_lowercase().contains(&query)
                || it.filename.to_lowercase().contains(&query)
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

fn sheet_header_icon_btn(
    which: Icon,
    label: impl Into<String>,
    active: impl IntoReactive<bool>,
    on_click: impl Fn() + 'static,
) -> View {
    let active = active.into_reactive();
    view()
        .w(px(32.0))
        .h(px(32.0))
        .rounded_lg()
        .bg(move || {
            if active.get() {
                c_rgba(0xFFFFFF, 0.20)
            } else {
                c_rgba(0xFFFFFF, 0.0)
            }
        })
        .hover(|s| s.bg(c_rgba(0xFFFFFF, 0.14)))
        .active(|s| s.bg(c_rgba(0xFFFFFF, 0.22)))
        .flex()
        .items_center()
        .justify_center()
        .cursor_pointer()
        .role(AccessibilityRole::Button)
        .label(label.into())
        .on_press(move |_: &PressEvent| on_click())
        .child(icon(which, 16.0))
}

fn playlist_sheet(state: CineState) -> View {
    view()
        .relative()
        .w_full()
        .max_w(px(610.0))
        .h_full()
        .rounded_t(px(16.0))
        .bg(c_rgba(0x050506, 0.94))
        .border_t_1()
        .border_l_1()
        .border_r_1()
        .border_color(c_rgba(0xFFFFFF, 0.13))
        .overflow_hidden()
        .flex()
        .flex_col()
        // HeaderBar: [Add, Search, Save]   [Playlist / N items]   [Close]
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
                // Left action group
                .child(
                    view()
                        .w(px(108.0))
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap(px(4.0))
                        .child(sheet_header_icon_btn(
                            Icon::ListAdd,
                            state.t("Add"),
                            move || state.playlist_add_menu_open.get(),
                            move || {
                                state.playlist_row_menu.set(None);
                                state.playlist_add_menu_open.update(|v| *v = !*v);
                            },
                        ))
                        .child(sheet_header_icon_btn(
                            Icon::Search,
                            state.t("Search"),
                            move || state.playlist_search_open.get(),
                            move || state.toggle_playlist_search(),
                        ))
                        .child(
                            sheet_header_icon_btn(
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
                        ),
                )
                // Center title + reactive item count subtitle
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
                // Right close button (same outer width as left group for true visual centering)
                .child(
                    view()
                        .w(px(108.0))
                        .flex()
                        .flex_row()
                        .items_center()
                        .justify_end()
                        .child(
                            view()
                                .w(px(30.0))
                                .h(px(30.0))
                                .rounded_full()
                                .bg(c_rgba(0xFFFFFF, 0.08))
                                .hover(|s| s.bg(c_rgba(0xFFFFFF, 0.16)))
                                .active(|s| s.bg(c_rgba(0xFFFFFF, 0.24)))
                                .flex()
                                .items_center()
                                .justify_center()
                                .cursor_pointer()
                                .role(AccessibilityRole::Button)
                                .label(state.t("Close"))
                                .on_press(move |_: &PressEvent| state.close_modal())
                                .child(icon(Icon::Close, 14.0)),
                        ),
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
                    .child(
                        view()
                            .w_full()
                            .max_w(px(340.0))
                            .h(px(34.0))
                            .px(px(10.0))
                            .rounded_lg()
                            .bg(c_rgb(BG_ELEVATED))
                            .border_1()
                            .border_color(c_rgba(0xFFFFFF, 0.14))
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap(px(8.0))
                            .child(icon(Icon::Search, 14.0).opacity(0.65))
                            .child(
                                input()
                                    .flex_1()
                                    .h(px(30.0))
                                    .bg(c_rgba(0x000000, 0.0))
                                    .text_color(c_rgb(TEXT_PRIMARY))
                                    .text_size(px(13.0))
                                    .label(state.t("Search playlist"))
                                    .placeholder(format!("{}…", state.t("Search")))
                                    .placeholder_color(c_rgb(TEXT_MUTED))
                                    .value(state.playlist_search)
                                    .on_change(move |q: &str| {
                                        state.playlist_search.set(q.to_owned());
                                    }),
                            )
                            .child(when(
                                move || !state.playlist_search.get().is_empty(),
                                move || {
                                    view()
                                        .w(px(22.0))
                                        .h(px(22.0))
                                        .rounded_full()
                                        .hover(|s| s.bg(c_rgba(0xFFFFFF, 0.14)))
                                        .flex()
                                        .items_center()
                                        .justify_center()
                                        .cursor_pointer()
                                        .role(AccessibilityRole::Button)
                                        .label(state.t("Clear Search"))
                                        .on_press(move |_: &PressEvent| {
                                            state.playlist_search.set(String::new());
                                        })
                                        .child(icon(Icon::Close, 11.0))
                                },
                            )),
                    )
            },
        ))
        .child(separator_line())
        // Scrollable Adwaita boxed card list (`cine-list-view`)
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
                            return view()
                                .w_full()
                                .py(px(64.0))
                                .flex()
                                .flex_col()
                                .items_center()
                                .justify_center()
                                .gap(px(6.0))
                                .child(
                                    text(state.t(if total == 0 {
                                        "Playlist is empty"
                                    } else {
                                        "No Results Found"
                                    }))
                                    .text_size(px(16.0))
                                    .font_weight(FontWeight::BOLD)
                                    .text_color(c_rgb(TEXT_SECONDARY)),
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
                            let parent_hint = parent_dir_label(&item.filename);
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

                            // Leading file-type icon
                            row = row.child(icon(kind_icon, 16.0).opacity(kind_opacity));

                            // Center title (+ subtle parent folder hint)
                            let mut text_col = view()
                                .flex_1()
                                .flex()
                                .flex_col()
                                .overflow_hidden()
                                .gap(px(1.0))
                                .child(
                                    text(item.title)
                                        .text_size(px(13.0))
                                        .font_weight(if is_playing {
                                            FontWeight::SEMIBOLD
                                        } else {
                                            FontWeight::NORMAL
                                        })
                                        .text_color(c_rgb(TEXT_PRIMARY))
                                        .opacity(kind_opacity)
                                        .truncate(),
                                );
                            if let Some(dir) = parent_hint {
                                text_col = text_col.child(
                                    text(dir)
                                        .text_size(px(11.0))
                                        .text_color(c_rgb(TEXT_MUTED))
                                        .truncate(),
                                );
                            }
                            row = row.child(text_col);

                            // Trailing playing indicator (matching original Cine) + subtle menu trigger
                            let mut trailing = view()
                                .flex()
                                .flex_row()
                                .items_center()
                                .gap(px(6.0));

                            if is_playing {
                                trailing = trailing.child(icon(Icon::Play, 14.0));
                            }

                            trailing = trailing.child(
                                view()
                                    .w(px(26.0))
                                    .h(px(26.0))
                                    .rounded_full()
                                    .bg(if row_menu_open {
                                        c_rgba(0xFFFFFF, 0.18)
                                    } else {
                                        c_rgba(0xFFFFFF, 0.0)
                                    })
                                    .hover(|s| s.bg(c_rgba(0xFFFFFF, 0.16)))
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

                            row = row.child(trailing);
                            card_list = card_list.child(row);

                            // Inline contextual action bar (opened by right-click or ⋯ button)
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
                                    ctx_bar = ctx_bar.child(row_ctx_chip(
                                        state.t("Move Up"),
                                        false,
                                        move || state.playlist_move_to_slot(idx, idx - 1),
                                    ));
                                }
                                if idx + 1 < total {
                                    ctx_bar = ctx_bar.child(row_ctx_chip(
                                        state.t("Move Down"),
                                        false,
                                        move || state.playlist_move_to_slot(idx, idx + 1),
                                    ));
                                }
                                if is_local {
                                    ctx_bar = ctx_bar.child(row_ctx_chip(
                                        state.t("Open Item Location"),
                                        false,
                                        move || {
                                            state.playlist_row_menu.set(None);
                                            state.reveal_file(path_clone.clone());
                                        },
                                    ));
                                }
                                ctx_bar = ctx_bar.child(row_ctx_chip(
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

fn row_ctx_chip(label: impl Into<String>, destructive: bool, on_click: impl Fn() + 'static) -> View {
    let label_str = label.into();
    view()
        .px(px(10.0))
        .py(px(5.0))
        .rounded_md()
        .bg(if destructive {
            c_rgba(DESTRUCTIVE, 0.20)
        } else {
            c_rgba(0xFFFFFF, 0.08)
        })
        .hover(move |s| {
            s.bg(if destructive {
                c_rgba(DESTRUCTIVE_HOVER, 0.34)
            } else {
                c_rgba(0xFFFFFF, 0.16)
            })
        })
        .cursor_pointer()
        .role(AccessibilityRole::Button)
        .label(label_str.clone())
        .on_press(move |_: &PressEvent| on_click())
        .child(
            text(label_str)
                .text_size(px(12.0))
                .font_weight(FontWeight::MEDIUM)
                .text_color(if destructive {
                    c_rgb(0xFF7B80)
                } else {
                    c_rgb(TEXT_PRIMARY)
                }),
        )
}

// --- Watch History Dialog -----------------------------------------------------------------

fn history_dialog(state: CineState) -> View {
    dialog_card(540.0, 520.0)
        .h(move || px((window().height.0 - 64.0).clamp(260.0, 520.0)))
        .child(
            view()
                .w_full()
                .px(px(18.0))
                .py(px(14.0))
                .flex()
                .flex_row()
                .items_center()
                .justify_between()
                .child(
                    view()
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap(px(10.0))
                        .child(
                            text(state.t("Watch History"))
                                .text_size(px(16.0))
                                .font_weight(FontWeight::BOLD)
                                .text_color(c_rgb(TEXT_PRIMARY)),
                        )
                        .child(when(
                            move || !state.history_groups.get().is_empty(),
                            move || {
                                let clear_lbl = state.t("Clear All");
                                view()
                                    .px(px(10.0))
                                    .py(px(4.0))
                                    .rounded_md()
                                    .bg(c_rgba(DESTRUCTIVE, 0.20))
                                    .hover(|s| s.bg(c_rgba(DESTRUCTIVE_HOVER, 0.35)))
                                    .cursor_pointer()
                                    .role(AccessibilityRole::Button)
                                    .label(clear_lbl.clone())
                                    .on_press(move |_: &PressEvent| state.clear_all_history())
                                    .child(
                                        text(clear_lbl)
                                            .text_size(px(12.0))
                                            .font_weight(FontWeight::MEDIUM)
                                            .text_color(c_rgb(0xFF7B80)),
                                    )
                            },
                        )),
                )
                .child(
                    view()
                        .w(px(30.0))
                        .h(px(30.0))
                        .rounded_full()
                        .bg(c_rgba(0xFFFFFF, 0.08))
                        .hover(|s| s.bg(c_rgba(0xFFFFFF, 0.16)))
                        .flex()
                        .items_center()
                        .justify_center()
                        .cursor_pointer()
                        .role(AccessibilityRole::Button)
                        .label(state.t("Close"))
                        .on_press(move |_: &PressEvent| state.close_modal())
                        .child(icon(Icon::Close, 14.0)),
                ),
        )
        .child(separator_line())
        .child(
            scroll().flex_1().child(
                view()
                    .w_full()
                    .p(px(16.0))
                    .flex()
                    .flex_col()
                    .gap(px(14.0))
                    .child(dynamic(move || {
                        let groups = state.history_groups.get();
                        let show_all = state.history_show_all.get();
                        if groups.is_empty() {
                            return view()
                                .w_full()
                                .py(px(48.0))
                                .flex()
                                .flex_col()
                                .items_center()
                                .gap(px(10.0))
                                .child(icon(Icon::History, 40.0))
                                .child(
                                    text(state.t("No Watch History"))
                                        .text_size(px(14.0))
                                        .text_color(c_rgb(TEXT_MUTED)),
                                )
                                .into_element();
                        }

                        let mut col = view().w_full().flex().flex_col().gap(px(14.0));
                        let mut rendered = 0usize;
                        let limit = if show_all { usize::MAX } else { 100 };
                        let mut total_entries = 0usize;

                        for g in &groups {
                            total_entries += g.entries.len();
                        }

                        for g in groups {
                            if rendered >= limit {
                                break;
                            }
                            let mut group_box = view()
                                .w_full()
                                .flex()
                                .flex_col()
                                .gap(px(5.0))
                                .child(
                                    text(g.display_date)
                                        .text_size(px(12.0))
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(c_rgb(TEXT_SECONDARY)),
                                );

                            for entry in g.entries {
                                if rendered >= limit {
                                    break;
                                }
                                rendered += 1;
                                let title = display_title_for_path(
                                    &entry.path,
                                    entry.title.as_deref(),
                                );
                                let play_path = entry.path.clone();
                                let rm_path = entry.path.clone();
                                let rm_time = entry.time;
                                let reveal_p = entry.path.clone();
                                let local = is_local_path(&entry.path);

                                let mut row = view()
                                    .w_full()
                                    .px(px(12.0))
                                    .py(px(9.0))
                                    .rounded_lg()
                                    .bg(c_rgba(0xFFFFFF, 0.04))
                                    .hover(|s| s.bg(c_rgba(0xFFFFFF, 0.11)))
                                    .flex()
                                    .flex_row()
                                    .items_center()
                                    .justify_between()
                                    .gap(px(8.0))
                                    .child(
                                        view()
                                            .flex_1()
                                            .overflow_hidden()
                                            .cursor_pointer()
                                            .on_press(move |_: &PressEvent| {
                                                state.load_single(&play_path, false);
                                                state.close_modal();
                                            })
                                            .child(
                                                text(title)
                                                    .text_size(px(13.0))
                                                    .text_color(c_rgb(TEXT_PRIMARY))
                                                    .truncate(),
                                            ),
                                    );

                                let mut btns = view().flex().flex_row().gap(px(4.0));
                                if local {
                                    btns = btns.child(small_icon_btn(
                                        Icon::Folder,
                                        state.t("Open Item Location"),
                                        move || state.reveal_file(reveal_p.clone()),
                                    ));
                                }
                                btns = btns.child(small_icon_btn(
                                    Icon::Trash,
                                    state.t("Remove from History"),
                                    move || state.remove_history_item(&rm_path, rm_time),
                                ));
                                row = row.child(btns);
                                group_box = group_box.child(row);
                            }

                            col = col.child(group_box);
                        }

                        if !show_all && total_entries > 100 {
                            col = col.child(
                                view()
                                    .w_full()
                                    .flex()
                                    .justify_center()
                                    .pt(px(6.0))
                                    .child(secondary_pill_button(state.t("Load All"), move || {
                                        state.history_show_all.set(true);
                                    })),
                            );
                        }

                        col.into_element()
                    })),
            ),
        )
}

// --- Preferences Dialog -------------------------------------------------------------------

fn preferences_dialog(state: CineState) -> View {
    let sub_lang_sig = signal(state.settings.get_untracked().subtitle_languages);
    let audio_lang_sig = signal(state.settings.get_untracked().audio_languages);
    let sub_color_sig = signal(state.settings.get_untracked().subtitle_color);
    let sub_font_sig = signal(state.settings.get_untracked().subtitle_font);
    let lang_example = state.t("Example: en,es,pt");

    dialog_card(540.0, 560.0)
        .h(move || px((window().height.0 - 64.0).clamp(260.0, 560.0)))
        .child(modal_header(state.t("Preferences"), None, state))
        .child(separator_line())
        .child(
            scroll().flex_1().child(
                view()
                    .w_full()
                    .p(px(16.0))
                    .flex()
                    .flex_col()
                    .gap(px(14.0))
                    // Playback group
                    .child(pref_section(
                        state.t("Playback & Window"),
                        view()
                            .w_full()
                            .flex()
                            .flex_col()
                            .gap(px(2.0))
                            .child(pref_switch_row(
                                state.t("Hardware Acceleration"),
                                Some(state.t("Use GPU for video decoding when available")),
                                move || state.settings.get().hwdec,
                                move |v| state.update_settings(|s| s.hwdec = v),
                            ))
                            .child(pref_switch_row(
                                state.t("Graphics Offload"),
                                Some(state.t(
                                    "Reduces resource usage; disable if you encounter playback issues",
                                )),
                                move || state.settings.get().graphics_offload,
                                move |v| state.update_settings(|s| s.graphics_offload = v),
                            ))
                            .child(pref_switch_row(
                                state.t("Normalize Volume"),
                                Some(state.t("Apply EBU R128 loudness normalization filter")),
                                move || state.settings.get().normalize_volume,
                                move |v| state.update_settings(|s| s.normalize_volume = v),
                            ))
                            .child(pref_switch_row(
                                state.t("Auto Window Resize"),
                                Some(state.t("Adapt window size when changing videos")),
                                move || state.settings.get().auto_window_resize,
                                move |v| state.update_settings(|s| s.auto_window_resize = v),
                            ))
                            .child(pref_switch_row(
                                state.t("Restore Saved Session"),
                                Some(state.t(
                                    "Pick up where you left off after saving from the menu",
                                )),
                                move || state.settings.get().save_session,
                                move |v| state.update_settings(|s| s.save_session = v),
                            ))
                            .child(pref_switch_row(
                                state.t("Save Video Position on Close"),
                                Some(state.t(
                                    "Also save options like brightness, subtitle delay, etc.",
                                )),
                                move || state.settings.get().save_video_position,
                                move |v| state.update_settings(|s| s.save_video_position = v),
                            )),
                    ))
                    // Subtitles group
                    .child(pref_section(
                        state.t("Subtitles"),
                        view()
                            .w_full()
                            .flex()
                            .flex_col()
                            .gap(px(8.0))
                            .child(pref_text_row(
                                state.t("Subtitle Font"),
                                "Adwaita Sans SemiBold",
                                sub_font_sig,
                                move |val| {
                                    sub_font_sig.set(val.clone());
                                    state.update_settings(|s| s.subtitle_font = val);
                                },
                            ))
                            .child(pref_text_row(
                                state.t("Subtitle Color"),
                                "#ebebeb",
                                sub_color_sig,
                                move |val| {
                                    sub_color_sig.set(val.clone());
                                    state.update_settings(|s| s.subtitle_color = val);
                                },
                            ))
                            .child(pref_stepper_row(
                                state,
                                state.t("Subtitle Scale"),
                                move || format!("{:.2}", state.settings.get().subtitle_scale),
                                move || {
                                    state.update_settings(|s| {
                                        s.subtitle_scale = (s.subtitle_scale - 0.05).max(0.1);
                                    });
                                },
                                move || {
                                    state.update_settings(|s| {
                                        s.subtitle_scale = (s.subtitle_scale + 0.05).min(3.0);
                                    });
                                },
                            ))
                            .child(pref_switch_row(
                                state.t("Subtitle Background"),
                                None,
                                move || state.settings.get().subtitle_bg,
                                move |v| state.update_settings(|s| s.subtitle_bg = v),
                            )),
                    ))
                    // Mouse actions group
                    .child(pref_section(
                        state.t("Mouse Click Actions"),
                        view()
                            .w_full()
                            .flex()
                            .flex_col()
                            .gap(px(6.0))
                            .child(pref_cycle_row(
                                state.t("Primary Click"),
                                move || state.t(state.settings.get().left_click.label()),
                                move || {
                                    state.update_settings(|s| s.left_click = s.left_click.next());
                                },
                            ))
                            .child(pref_cycle_row(
                                state.t("Secondary Click"),
                                move || state.t(state.settings.get().right_click.label()),
                                move || {
                                    state.update_settings(|s| s.right_click = s.right_click.next());
                                },
                            )),
                    ))
                    // Languages group
                    .child(pref_section(
                        state.t("Preferred Languages"),
                        view()
                            .w_full()
                            .flex()
                            .flex_col()
                            .gap(px(8.0))
                            .child(pref_text_row(
                                state.t("Preferred Subtitle Languages"),
                                lang_example.clone(),
                                sub_lang_sig,
                                move |val| {
                                    sub_lang_sig.set(val.clone());
                                    state.update_settings(|s| s.subtitle_languages = val);
                                },
                            ))
                            .child(pref_text_row(
                                state.t("Preferred Audio Languages"),
                                lang_example,
                                audio_lang_sig,
                                move |val| {
                                    audio_lang_sig.set(val.clone());
                                    state.update_settings(|s| s.audio_languages = val);
                                },
                            )),
                    ))
                    // Config folder button
                    .child({
                        let cfg_label = state.t("Open Config Folder");
                        view()
                            .w_full()
                            .px(px(14.0))
                            .py(px(12.0))
                            .rounded_xl()
                            .bg(c_rgb(BG_ELEVATED))
                            .hover(|s| s.bg(c_rgba(0xFFFFFF, 0.12)))
                            .flex()
                            .flex_row()
                            .items_center()
                            .justify_between()
                            .cursor_pointer()
                            .role(AccessibilityRole::Button)
                            .label(cfg_label.clone())
                            .on_press(move |_: &PressEvent| state.open_config_folder())
                            .child(
                                text(cfg_label)
                                    .text_size(px(13.0))
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(c_rgb(TEXT_PRIMARY)),
                            )
                            .child(
                                text("›")
                                    .text_size(px(16.0))
                                    .text_color(c_rgb(TEXT_SECONDARY)),
                            )
                    }),
            ),
        )
}

fn pref_section(title: impl Into<String>, content: View) -> View {
    view()
        .w_full()
        .flex()
        .flex_col()
        .gap(px(6.0))
        .child(
            text(title.into())
                .text_size(px(12.0))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(c_rgb(TEXT_SECONDARY)),
        )
        .child(
            view()
                .w_full()
                .p(px(10.0))
                .rounded_xl()
                .bg(c_rgb(BG_ELEVATED))
                .child(content),
        )
}

fn pref_switch_row(
    title: impl Into<String>,
    subtitle: Option<String>,
    checked: impl Fn() -> bool + Copy + 'static,
    on_toggle: impl Fn(bool) + 'static,
) -> View {
    let title_str = title.into();
    let mut left = view()
        .flex_1()
        .flex()
        .flex_col()
        .gap(px(2.0))
        .child(
            text(title_str.clone())
                .text_size(px(13.0))
                .font_weight(FontWeight::MEDIUM)
                .text_color(c_rgb(TEXT_PRIMARY)),
        );
    if let Some(sub) = subtitle {
        left = left.child(
            text(sub)
                .text_size(px(11.0))
                .text_color(c_rgb(TEXT_MUTED)),
        );
    }

    view()
        .w_full()
        .py(px(6.0))
        .flex()
        .flex_row()
        .items_center()
        .justify_between()
        .gap(px(12.0))
        .child(left)
        .child(
            switch()
                .checked(checked)
                .accessibility_label(Some(SharedString::from(title_str)))
                .track_class(Some(SharedString::from(
                    "w-11 h-6 p-0.5 rounded-full flex items-center cursor-pointer bg-white/20 checked:bg-[#3584e4]",
                )))
                .thumb_class(Some(SharedString::from(
                    "size-5 rounded-full bg-white checked:translate-x-5",
                )))
                .on_change(move |v: &bool| on_toggle(*v)),
        )
}

fn pref_text_row(
    title: impl Into<String>,
    placeholder: impl Into<String>,
    val: Signal<String>,
    on_change: impl Fn(String) + 'static,
) -> View {
    view()
        .w_full()
        .flex()
        .flex_row()
        .items_center()
        .justify_between()
        .gap(px(12.0))
        .child(
            text(title.into())
                .text_size(px(13.0))
                .font_weight(FontWeight::MEDIUM)
                .text_color(c_rgb(TEXT_PRIMARY)),
        )
        .child(
            input()
                .w(px(210.0))
                .h(px(32.0))
                .px(px(10.0))
                .rounded_lg()
                .bg(c_rgb(BG_SURFACE))
                .border_1()
                .border_color(c_rgba(0xFFFFFF, 0.12))
                .text_color(c_rgb(TEXT_PRIMARY))
                .text_size(px(12.0))
                .placeholder(placeholder.into())
                .placeholder_color(c_rgb(TEXT_MUTED))
                .value(val)
                .on_change(move |v: &str| on_change(v.to_owned())),
        )
}

fn pref_stepper_row(
    state: CineState,
    title: impl Into<String>,
    value_text: impl Fn() -> String + 'static,
    on_dec: impl Fn() + 'static,
    on_inc: impl Fn() + 'static,
) -> View {
    view()
        .w_full()
        .py(px(4.0))
        .flex()
        .flex_row()
        .items_center()
        .justify_between()
        .child(
            text(title.into())
                .text_size(px(13.0))
                .font_weight(FontWeight::MEDIUM)
                .text_color(c_rgb(TEXT_PRIMARY)),
        )
        .child(
            view()
                .flex()
                .flex_row()
                .items_center()
                .gap(px(8.0))
                .child(small_action_btn("−", state.t("Decrease"), on_dec))
                .child(
                    text(value_text)
                        .w(px(42.0))
                        .text_size(px(12.0))
                        .text_color(c_rgb(TEXT_PRIMARY)),
                )
                .child(small_action_btn("+", state.t("Increase"), on_inc)),
        )
}

fn pref_cycle_row(
    title: impl Into<String>,
    label: impl Fn() -> String + 'static,
    on_cycle: impl Fn() + 'static,
) -> View {
    let title_str = title.into();
    view()
        .w_full()
        .py(px(4.0))
        .flex()
        .flex_row()
        .items_center()
        .justify_between()
        .child(
            text(title_str.clone())
                .text_size(px(13.0))
                .font_weight(FontWeight::MEDIUM)
                .text_color(c_rgb(TEXT_PRIMARY)),
        )
        .child(
            view()
                .px(px(12.0))
                .py(px(6.0))
                .rounded_lg()
                .bg(c_rgba(0xFFFFFF, 0.10))
                .hover(|s| s.bg(c_rgba(0xFFFFFF, 0.18)))
                .cursor_pointer()
                .role(AccessibilityRole::Button)
                .label(title_str)
                .on_press(move |_: &PressEvent| on_cycle())
                .child(
                    text(label)
                        .text_size(px(12.0))
                        .text_color(c_rgb(TEXT_PRIMARY)),
                ),
        )
}

// --- Keyboard Shortcuts Dialog ------------------------------------------------------------

fn shortcuts_dialog(state: CineState) -> View {
    let mut content = view()
        .w_full()
        .p(px(16.0))
        .flex()
        .flex_col()
        .gap(px(16.0));

    for sec in SHORTCUT_SECTIONS {
        let mut group = view()
            .w_full()
            .p(px(10.0))
            .rounded_xl()
            .bg(c_rgb(BG_ELEVATED))
            .flex()
            .flex_col()
            .gap(px(6.0));

        for (desc, keys) in sec.items {
            group = group.child(
                view()
                    .w_full()
                    .flex()
                    .flex_row()
                    .items_center()
                    .justify_between()
                    .child(
                        text(state.t(desc))
                            .text_size(px(13.0))
                            .text_color(c_rgb(TEXT_PRIMARY)),
                    )
                    .child(
                        view()
                            .px(px(8.0))
                            .py(px(3.0))
                            .rounded_md()
                            .bg(c_rgba(0xFFFFFF, 0.08))
                            .child(
                                text(*keys)
                                    .text_size(px(11.0))
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(c_rgb(TEXT_SECONDARY)),
                            ),
                    ),
            );
        }

        content = content.child(
            view()
                .w_full()
                .flex()
                .flex_col()
                .gap(px(6.0))
                .child(
                    text(state.t(sec.title))
                        .text_size(px(12.0))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(c_rgb(TEXT_SECONDARY)),
                )
                .child(group),
        );
    }

    dialog_card(540.0, 540.0)
        .h(move || px((window().height.0 - 64.0).clamp(260.0, 540.0)))
        .child(modal_header(state.t("Keyboard Shortcuts"), None, state))
        .child(separator_line())
        .child(scroll().flex_1().child(content))
}

// --- About Dialog -------------------------------------------------------------------------

fn about_dialog(state: CineState) -> View {
    dialog_card(400.0, 360.0)
        .child(modal_header(state.t("About Cine"), None, state))
        .child(separator_line())
        .child(
            view()
                .w_full()
                .p(px(24.0))
                .flex()
                .flex_col()
                .items_center()
                .gap(px(10.0))
                .child(app_logo(76.0))
                .child(
                    text("Cine")
                        .text_size(px(22.0))
                        .font_weight(FontWeight::BOLD)
                        .text_color(c_rgb(TEXT_PRIMARY)),
                )
                .child(
                    text(state.t("Rust + NSH (Native Shell) + libmpv"))
                        .text_size(px(13.0))
                        .text_color(c_rgb(ACCENT)),
                )
                .child(
                    text(state.t(
                        "Clean, distraction-free video player powered by libmpv OpenGL rendering inside a native Rust NSH shell.",
                    ))
                    .text_size(px(12.0))
                    .text_color(c_rgb(TEXT_SECONDARY)),
                )
                .child(
                    text("Version 0.1.0 · GPL-3.0-or-later")
                        .text_size(px(11.0))
                        .text_color(c_rgb(TEXT_MUTED)),
                ),
        )
}

// --- Small Helpers ------------------------------------------------------------------------

fn small_action_btn(
    text_label: &'static str,
    a11y: impl Into<String>,
    on_click: impl Fn() + 'static,
) -> View {
    view()
        .w(px(26.0))
        .h(px(26.0))
        .rounded_md()
        .bg(c_rgba(0xFFFFFF, 0.08))
        .hover(|s| s.bg(c_rgba(0xFFFFFF, 0.16)))
        .flex()
        .items_center()
        .justify_center()
        .cursor_pointer()
        .role(AccessibilityRole::Button)
        .label(a11y.into())
        .on_press(move |_: &PressEvent| on_click())
        .child(
            text(text_label)
                .text_size(px(12.0))
                .font_weight(FontWeight::BOLD)
                .text_color(c_rgb(TEXT_PRIMARY)),
        )
}

fn small_icon_btn(
    which: Icon,
    a11y: impl Into<String>,
    on_click: impl Fn() + 'static,
) -> View {
    view()
        .w(px(26.0))
        .h(px(26.0))
        .rounded_md()
        .bg(c_rgba(0xFFFFFF, 0.06))
        .hover(|s| s.bg(c_rgba(0xFFFFFF, 0.16)))
        .flex()
        .items_center()
        .justify_center()
        .cursor_pointer()
        .role(AccessibilityRole::Button)
        .label(a11y.into())
        .on_press(move |_: &PressEvent| on_click())
        .child(icon(which, 13.0))
}
