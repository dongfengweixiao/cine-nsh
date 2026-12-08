//! Modal dialogs for Cine: Open URL, Playlist, Watch History, Preferences, Shortcuts, and About.

use nsh_base::{input, switch};
use nsh_core::prelude::*;

use crate::{
    config::{display_title_for_path, is_local_path},
    shortcuts::SHORTCUT_SECTIONS,
    state::{ActiveModal, CineState},
    ui::{
        icons::{Icon, app_logo, icon},
        theme::{
            ACCENT, ACCENT_SOFT, BG_ELEVATED, BG_SURFACE, DESTRUCTIVE, DESTRUCTIVE_HOVER,
            TEXT_MUTED, TEXT_PRIMARY, TEXT_SECONDARY, c_rgb, c_rgba, modal_backdrop_bg,
            primary_pill_button, secondary_pill_button, separator_line,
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
        ActiveModal::Playlist => modal_shell(state, playlist_dialog(state)).into_element(),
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

fn modal_header(title: &'static str, subtitle: Option<String>, state: CineState) -> View {
    let mut title_col = view().flex().flex_col().gap(px(2.0)).child(
        text(title)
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
                .label("Close")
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
    let title = if append { "Add URL" } else { "Open URL" };
    let action_label = if append { "Add" } else { "Open" };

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
                    text("Enter a video stream URL (HTTP/HTTPS, HLS, YouTube via yt-dlp, or local path):")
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
                        .child(secondary_pill_button("Cancel", move || state.close_modal()))
                        .child(primary_pill_button(action_label, submit)),
                ),
        )
}

// --- Playlist Dialog ----------------------------------------------------------------------

fn playlist_dialog(state: CineState) -> View {
    let count = state.playlist.get().len();
    let subtitle = if count == 1 {
        "1 item".to_owned()
    } else {
        format!("{count} items")
    };

    dialog_card(580.0, 540.0)
        .child(modal_header("Playlist", Some(subtitle), state))
        .child(separator_line())
        // Toolbar: Add Files, Add Folder, Add URL, Save M3U8, Search
        .child(
            view()
                .w_full()
                .px(px(16.0))
                .py(px(10.0))
                .flex()
                .flex_row()
                .items_center()
                .justify_between()
                .gap(px(8.0))
                .child(
                    view()
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap(px(6.0))
                        .child(toolbar_chip("+ Files", move || state.prompt_open_files(true)))
                        .child(toolbar_chip("+ Folder", move || {
                            state.prompt_open_folder(true);
                        }))
                        .child(toolbar_chip("+ URL", move || {
                            state.open_modal(ActiveModal::OpenUrl { append: true });
                        }))
                        .child(toolbar_chip("Save .m3u8", move || {
                            state.prompt_save_playlist();
                        })),
                )
                .child(
                    input()
                        .w(px(180.0))
                        .h(px(32.0))
                        .px(px(10.0))
                        .rounded_lg()
                        .bg(c_rgb(BG_ELEVATED))
                        .border_1()
                        .border_color(c_rgba(0xFFFFFF, 0.12))
                        .text_color(c_rgb(TEXT_PRIMARY))
                        .text_size(px(12.0))
                        .placeholder("Search…")
                        .placeholder_color(c_rgb(TEXT_MUTED))
                        .value(state.playlist_search)
                        .on_change(move |q: &str| state.playlist_search.set(q.to_owned())),
                ),
        )
        .child(separator_line())
        .child(
            scroll().flex_1().child(
                view()
                    .w_full()
                    .p(px(12.0))
                    .flex()
                    .flex_col()
                    .gap(px(6.0))
                    .child(dynamic(move || {
                        let query = state.playlist_search.get().trim().to_lowercase();
                        let items = state.playlist.get();
                        let total = items.len();
                        let filtered: Vec<_> = items
                            .into_iter()
                            .filter(|it| {
                                query.is_empty()
                                    || it.title.to_lowercase().contains(&query)
                                    || it.filename.to_lowercase().contains(&query)
                            })
                            .collect();

                        if filtered.is_empty() {
                            return view()
                                .w_full()
                                .py(px(40.0))
                                .flex()
                                .items_center()
                                .justify_center()
                                .child(
                                    text(if total == 0 {
                                        "Playlist is empty"
                                    } else {
                                        "No Results Found"
                                    })
                                    .text_size(px(14.0))
                                    .text_color(c_rgb(TEXT_MUTED)),
                                )
                                .into_element();
                        }

                        let mut col = view().w_full().flex().flex_col().gap(px(4.0));
                        for item in filtered {
                            let idx = item.index;
                            let is_playing = item.playing;
                            let path_clone = item.filename.clone();
                            let is_local = is_local_path(&item.filename);

                            let mut row = view()
                                .w_full()
                                .px(px(12.0))
                                .py(px(9.0))
                                .rounded_lg()
                                .bg(if is_playing {
                                    c_rgb(ACCENT_SOFT)
                                } else {
                                    c_rgba(0xFFFFFF, 0.04)
                                })
                                .hover(|s| s.bg(c_rgba(0xFFFFFF, 0.11)))
                                .flex()
                                .flex_row()
                                .items_center()
                                .justify_between()
                                .gap(px(10.0))
                                .child(
                                    view()
                                        .flex_1()
                                        .flex()
                                        .flex_row()
                                        .items_center()
                                        .gap(px(10.0))
                                        .overflow_hidden()
                                        .cursor_pointer()
                                        .on_press(move |_: &PressEvent| state.playlist_play(idx))
                                        .child(icon(
                                            if is_playing {
                                                Icon::Play
                                            } else if is_local {
                                                Icon::VideoGeneric
                                            } else {
                                                Icon::Globe
                                            },
                                            15.0,
                                        ))
                                        .child(
                                            text(item.title)
                                                .text_size(px(13.0))
                                                .font_weight(if is_playing {
                                                    FontWeight::SEMIBOLD
                                                } else {
                                                    FontWeight::NORMAL
                                                })
                                                .text_color(c_rgb(TEXT_PRIMARY))
                                                .truncate(),
                                        ),
                                );

                            let mut actions = view()
                                .flex()
                                .flex_row()
                                .items_center()
                                .gap(px(4.0));

                            if idx > 0 {
                                actions = actions.child(small_action_btn("↑", "Move Up", move || {
                                    state.playlist_move(idx, idx - 1);
                                }));
                            }
                            if idx + 1 < total {
                                actions = actions.child(small_action_btn(
                                    "↓",
                                    "Move Down",
                                    move || {
                                        state.playlist_move(idx, idx + 2);
                                    },
                                ));
                            }
                            if is_local {
                                actions = actions.child(small_icon_btn(
                                    Icon::Folder,
                                    "Open Item Location",
                                    move || state.reveal_file(path_clone.clone()),
                                ));
                            }
                            actions = actions.child(small_icon_btn(
                                Icon::Trash,
                                "Remove from Playlist",
                                move || state.playlist_remove(idx),
                            ));

                            row = row.child(actions);
                            col = col.child(row);
                        }
                        col.into_element()
                    })),
            ),
        )
}

// --- Watch History Dialog -----------------------------------------------------------------

fn history_dialog(state: CineState) -> View {
    dialog_card(540.0, 520.0)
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
                            text("Watch History")
                                .text_size(px(16.0))
                                .font_weight(FontWeight::BOLD)
                                .text_color(c_rgb(TEXT_PRIMARY)),
                        )
                        .child(when(
                            move || !state.history_groups.get().is_empty(),
                            move || {
                                view()
                                    .px(px(10.0))
                                    .py(px(4.0))
                                    .rounded_md()
                                    .bg(c_rgba(DESTRUCTIVE, 0.20))
                                    .hover(|s| s.bg(c_rgba(DESTRUCTIVE_HOVER, 0.35)))
                                    .cursor_pointer()
                                    .role(AccessibilityRole::Button)
                                    .label("Clear All")
                                    .on_press(move |_: &PressEvent| state.clear_all_history())
                                    .child(
                                        text("Clear All")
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
                        .label("Close")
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
                                    text("No Watch History")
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
                                        "Open Item Location",
                                        move || state.reveal_file(reveal_p.clone()),
                                    ));
                                }
                                btns = btns.child(small_icon_btn(
                                    Icon::Trash,
                                    "Remove from History",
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
                                    .child(secondary_pill_button("Load All", move || {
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

    dialog_card(540.0, 560.0)
        .child(modal_header("Preferences", None, state))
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
                        "Playback & Window",
                        view()
                            .w_full()
                            .flex()
                            .flex_col()
                            .gap(px(2.0))
                            .child(pref_switch_row(
                                "Hardware Acceleration",
                                Some("Use GPU for video decoding when available"),
                                move || state.settings.get().hwdec,
                                move |v| state.update_settings(|s| s.hwdec = v),
                            ))
                            .child(pref_switch_row(
                                "Graphics Offload",
                                Some("Reduces resource usage; disable if you encounter issues"),
                                move || state.settings.get().graphics_offload,
                                move |v| state.update_settings(|s| s.graphics_offload = v),
                            ))
                            .child(pref_switch_row(
                                "Normalize Volume",
                                Some("Apply EBU R128 loudness normalization filter"),
                                move || state.settings.get().normalize_volume,
                                move |v| state.update_settings(|s| s.normalize_volume = v),
                            ))
                            .child(pref_switch_row(
                                "Auto Window Resize",
                                Some("Adapt window size when changing videos"),
                                move || state.settings.get().auto_window_resize,
                                move |v| state.update_settings(|s| s.auto_window_resize = v),
                            ))
                            .child(pref_switch_row(
                                "Restore Saved Session",
                                Some("Pick up where you left off after saving from the menu"),
                                move || state.settings.get().save_session,
                                move |v| state.update_settings(|s| s.save_session = v),
                            ))
                            .child(pref_switch_row(
                                "Save Video Position on Close",
                                Some("Also save options like brightness, subtitle delay, etc."),
                                move || state.settings.get().save_video_position,
                                move |v| state.update_settings(|s| s.save_video_position = v),
                            )),
                    ))
                    // Subtitles group
                    .child(pref_section(
                        "Subtitles",
                        view()
                            .w_full()
                            .flex()
                            .flex_col()
                            .gap(px(8.0))
                            .child(pref_text_row(
                                "Subtitle Font",
                                "Adwaita Sans SemiBold",
                                sub_font_sig,
                                move |val| {
                                    sub_font_sig.set(val.clone());
                                    state.update_settings(|s| s.subtitle_font = val);
                                },
                            ))
                            .child(pref_text_row(
                                "Subtitle Color",
                                "#ebebeb",
                                sub_color_sig,
                                move |val| {
                                    sub_color_sig.set(val.clone());
                                    state.update_settings(|s| s.subtitle_color = val);
                                },
                            ))
                            .child(pref_stepper_row(
                                "Subtitle Scale",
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
                                "Subtitle Background Box",
                                None,
                                move || state.settings.get().subtitle_bg,
                                move |v| state.update_settings(|s| s.subtitle_bg = v),
                            )),
                    ))
                    // Mouse actions group
                    .child(pref_section(
                        "Mouse Click Actions",
                        view()
                            .w_full()
                            .flex()
                            .flex_col()
                            .gap(px(6.0))
                            .child(pref_cycle_row(
                                "Primary Click",
                                move || state.settings.get().left_click.label().to_owned(),
                                move || {
                                    state.update_settings(|s| s.left_click = s.left_click.next());
                                },
                            ))
                            .child(pref_cycle_row(
                                "Secondary Click",
                                move || state.settings.get().right_click.label().to_owned(),
                                move || {
                                    state.update_settings(|s| s.right_click = s.right_click.next());
                                },
                            )),
                    ))
                    // Languages group
                    .child(pref_section(
                        "Preferred Languages",
                        view()
                            .w_full()
                            .flex()
                            .flex_col()
                            .gap(px(8.0))
                            .child(pref_text_row(
                                "Subtitle Languages",
                                "en,zh,ja",
                                sub_lang_sig,
                                move |val| {
                                    sub_lang_sig.set(val.clone());
                                    state.update_settings(|s| s.subtitle_languages = val);
                                },
                            ))
                            .child(pref_text_row(
                                "Audio Languages",
                                "en,zh,ja",
                                audio_lang_sig,
                                move |val| {
                                    audio_lang_sig.set(val.clone());
                                    state.update_settings(|s| s.audio_languages = val);
                                },
                            )),
                    ))
                    // Config folder button
                    .child(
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
                            .label("Open Config Folder")
                            .on_press(move |_: &PressEvent| state.open_config_folder())
                            .child(
                                text("Open Config Folder")
                                    .text_size(px(13.0))
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(c_rgb(TEXT_PRIMARY)),
                            )
                            .child(
                                text("›")
                                    .text_size(px(16.0))
                                    .text_color(c_rgb(TEXT_SECONDARY)),
                            ),
                    ),
            ),
        )
}

fn pref_section(title: &'static str, content: View) -> View {
    view()
        .w_full()
        .flex()
        .flex_col()
        .gap(px(6.0))
        .child(
            text(title)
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
    title: &'static str,
    subtitle: Option<&'static str>,
    checked: impl Fn() -> bool + Copy + 'static,
    on_toggle: impl Fn(bool) + 'static,
) -> View {
    let mut left = view()
        .flex_1()
        .flex()
        .flex_col()
        .gap(px(2.0))
        .child(
            text(title)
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
                .accessibility_label(Some(SharedString::from(title)))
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
    title: &'static str,
    placeholder: &'static str,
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
            text(title)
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
                .placeholder(placeholder)
                .placeholder_color(c_rgb(TEXT_MUTED))
                .value(val)
                .on_change(move |v: &str| on_change(v.to_owned())),
        )
}

fn pref_stepper_row(
    title: &'static str,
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
            text(title)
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
                .child(small_action_btn("−", "Decrease", on_dec))
                .child(
                    text(value_text)
                        .w(px(42.0))
                        .text_size(px(12.0))
                        .text_color(c_rgb(TEXT_PRIMARY)),
                )
                .child(small_action_btn("+", "Increase", on_inc)),
        )
}

fn pref_cycle_row(
    title: &'static str,
    label: impl Fn() -> String + 'static,
    on_cycle: impl Fn() + 'static,
) -> View {
    view()
        .w_full()
        .py(px(4.0))
        .flex()
        .flex_row()
        .items_center()
        .justify_between()
        .child(
            text(title)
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
                .label(title)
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
                        text(*desc)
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
                    text(sec.title)
                        .text_size(px(12.0))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(c_rgb(TEXT_SECONDARY)),
                )
                .child(group),
        );
    }

    dialog_card(540.0, 540.0)
        .child(modal_header("Keyboard Shortcuts", None, state))
        .child(separator_line())
        .child(scroll().flex_1().child(content))
}

// --- About Dialog -------------------------------------------------------------------------

fn about_dialog(state: CineState) -> View {
    dialog_card(400.0, 360.0)
        .child(modal_header("About Cine", None, state))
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
                    text("Rust + NSH (Native Shell) + libmpv")
                        .text_size(px(13.0))
                        .text_color(c_rgb(ACCENT)),
                )
                .child(
                    text("Clean, distraction-free video player powered by libmpv OpenGL rendering inside a native Rust NSH shell.")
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

fn toolbar_chip(label: &'static str, on_click: impl Fn() + 'static) -> View {
    view()
        .px(px(10.0))
        .py(px(6.0))
        .rounded_lg()
        .bg(c_rgba(0xFFFFFF, 0.09))
        .hover(|s| s.bg(c_rgba(0xFFFFFF, 0.16)))
        .cursor_pointer()
        .role(AccessibilityRole::Button)
        .label(label)
        .on_press(move |_: &PressEvent| on_click())
        .child(
            text(label)
                .text_size(px(12.0))
                .font_weight(FontWeight::MEDIUM)
                .text_color(c_rgb(TEXT_PRIMARY)),
        )
}

fn small_action_btn(
    text_label: &'static str,
    a11y: &'static str,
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
        .label(a11y)
        .on_press(move |_: &PressEvent| on_click())
        .child(
            text(text_label)
                .text_size(px(12.0))
                .font_weight(FontWeight::BOLD)
                .text_color(c_rgb(TEXT_PRIMARY)),
        )
}

fn small_icon_btn(which: Icon, a11y: &'static str, on_click: impl Fn() + 'static) -> View {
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
        .label(a11y)
        .on_press(move |_: &PressEvent| on_click())
        .child(icon(which, 13.0))
}
