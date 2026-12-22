//! Anchored `nsh-longbridge` menus & popovers for the OSD header and playback bar:
//! OpenMenu, MainMenu, Volume, Subtitles, Audio, Video, Chapters, and Options.

use nsh_core::prelude::*;
use nsh_longbridge::{
    DropdownMenuElement, DropdownMenuEvent, PopoverElement, PopoverEvent, SliderBubble,
    SliderFormat, SliderValue, dropdown_menu, dropdown_menu_item, dropdown_menu_radio_group,
    dropdown_menu_radio_item, dropdown_menu_separator, dropdown_menu_shortcut, popover,
    slider as lb_slider,
};
use serde_json::json;

use crate::{
    state::{ActiveModal, ActivePopover, CineState},
    ui::{
        components::osd_toggle_button,
        icons::{Icon, icon},
        options_panel::options_panel,
        theme::TEXT_MUTED,
    },
};

/// Legacy compatibility hook — all popovers and menus are now anchored directly to their triggers
/// in `osd_header_bar` and `osd_controls_bar` via `nsh-longbridge::Popover` / `DropdownMenu`.
pub fn active_popover_layer(_state: CineState) -> AnyElement {
    view().into_element()
}

fn sync_popover_open(state: CineState, which: ActivePopover, open: bool) {
    if open {
        if which == ActivePopover::Options {
            state.send_mpv("refresh_options", json!({}));
        }
        state.active_popover.set(which);
        state.osd_visible.set(true);
    } else if state.active_popover.get_untracked() == which {
        state.active_popover.set(ActivePopover::None);
        if !state.idle.get_untracked() {
            state.bump_osd();
        }
    }
}

/// Anchored Open menu (`DropdownMenu`) attached to the top-left `Open` button.
pub fn open_menu_dropdown(state: CineState, trigger_el: impl IntoElement) -> DropdownMenuElement {
    dropdown_menu()
        .open(move || Some(state.active_popover.get() == ActivePopover::OpenMenu))
        .placement(Placement::Bottom)
        .align(Align::Start)
        .content_class(Some(SharedString::from("w-56")))
        .on_open_change(move |e: &DropdownMenuEvent| {
            if let DropdownMenuEvent::OpenChange(open, _) = e {
                sync_popover_open(state, ActivePopover::OpenMenu, *open);
            }
        })
        .trigger(trigger_el)
        .child(
            dropdown_menu_item()
                .on_select(move || state.prompt_open_files(false))
                .child(state.t("Open Files"))
                .child(dropdown_menu_shortcut().child("Ctrl+O")),
        )
        .child(
            dropdown_menu_item()
                .on_select(move || state.prompt_open_folder(false))
                .child(state.t("Open Folder"))
                .child(dropdown_menu_shortcut().child("Ctrl+I")),
        )
        .child(
            dropdown_menu_item()
                .on_select(move || state.open_modal(ActiveModal::OpenUrl { append: false }))
                .child(state.t("Open URL"))
                .child(dropdown_menu_shortcut().child("Ctrl+U")),
        )
        .child(dropdown_menu_separator())
        .child(
            dropdown_menu_item()
                .on_select(move || state.prompt_open_files(true))
                .child(state.t("Add Files"))
                .child(dropdown_menu_shortcut().child("Shift+Ctrl+O")),
        )
        .child(
            dropdown_menu_item()
                .on_select(move || state.prompt_open_folder(true))
                .child(state.t("Add Folder"))
                .child(dropdown_menu_shortcut().child("Shift+Ctrl+I")),
        )
        .child(
            dropdown_menu_item()
                .on_select(move || state.open_modal(ActiveModal::OpenUrl { append: true }))
                .child(state.t("Add URL"))
                .child(dropdown_menu_shortcut().child("Shift+Ctrl+U")),
        )
        .child(dropdown_menu_separator())
        .child(
            dropdown_menu_item()
                .on_select(move || state.prompt_add_subtitle())
                .child(state.t("Add Subtitle Track")),
        )
        .child(
            dropdown_menu_item()
                .on_select(move || state.prompt_add_audio())
                .child(state.t("Add Audio Track")),
        )
        .child(dropdown_menu_separator())
        .child(
            dropdown_menu_item()
                .on_select(move || state.open_modal(ActiveModal::History))
                .child(state.t("Watch History"))
                .child(dropdown_menu_shortcut().child("Ctrl+H")),
        )
}

/// Anchored Main Menu (`DropdownMenu`) attached to the top-right menu button / slot.
pub fn main_menu_dropdown(state: CineState, trigger_el: impl IntoElement) -> DropdownMenuElement {
    dropdown_menu()
        .open(move || Some(state.active_popover.get() == ActivePopover::MainMenu))
        .placement(Placement::Bottom)
        .align(Align::End)
        .content_class(Some(SharedString::from("w-60")))
        .on_open_change(move |e: &DropdownMenuEvent| {
            if let DropdownMenuEvent::OpenChange(open, _) = e {
                sync_popover_open(state, ActivePopover::MainMenu, *open);
            }
        })
        .trigger(trigger_el)
        .child(
            dropdown_menu_item()
                .on_select(move || state.spawn_new_window())
                .child(state.t("New Window"))
                .child(dropdown_menu_shortcut().child("Ctrl+N")),
        )
        .child(
            dropdown_menu_item()
                .on_select(move || state.open_modal(ActiveModal::Preferences))
                .child(state.t("Preferences"))
                .child(dropdown_menu_shortcut().child("Ctrl+,")),
        )
        .child(
            dropdown_menu_item()
                .on_select(move || state.open_modal(ActiveModal::Shortcuts))
                .child(state.t("Keyboard Shortcuts"))
                .child(dropdown_menu_shortcut().child("Ctrl+?")),
        )
        .child(
            dropdown_menu_item()
                .on_select(move || state.open_modal(ActiveModal::About))
                .child(state.t("About Cine NSH")),
        )
        .child(dropdown_menu_separator())
        .child(
            dropdown_menu_item()
                .on_select(move || state.save_session(true))
                .child(state.t("Clear Session and Stop")),
        )
        .child(dropdown_menu_separator())
        .child(
            dropdown_menu_item()
                .on_select(move || state.save_session(false))
                .child(state.t("Save Session"))
                .child(dropdown_menu_shortcut().child("Shift+Ctrl+S")),
        )
        .child(
            dropdown_menu_item()
                .on_select(move || state.save_session_and_close())
                .child(state.t("Save Session and Close"))
                .child(dropdown_menu_shortcut().child("Shift+Q")),
        )
}

/// Anchored Volume `Popover` containing a mute toggle + `nsh-longbridge::Slider` with 100% mark
/// and value bubble.
pub fn volume_popover_anchor(state: CineState, trigger_el: impl IntoElement) -> PopoverElement {
    popover()
        .open(move || Some(state.active_popover.get() == ActivePopover::Volume))
        .placement(Placement::Top)
        .align(Align::Center)
        .style(|s| s.w(px(260.0)).p(px(12.0)))
        .on_open_change(move |e: &PopoverEvent| {
            if let PopoverEvent::OpenChange(open, _) = e {
                sync_popover_open(state, ActivePopover::Volume, *open);
            }
        })
        .trigger(trigger_el)
        .child(
            view()
                .w_full()
                .flex()
                .flex_row()
                .items_center()
                .gap(px(10.0))
                .on_wheel(move |e: &WheelEvent| {
                    let dy = e.delta.points(px(20.0)).y.0;
                    if dy.abs() > 0.01 {
                        state.add_volume(if dy < 0.0 { 5.0 } else { -5.0 });
                    }
                })
                .child(osd_toggle_button(
                    icon(Icon::VolMute, 16.0),
                    state.t("Mute/Unmute"),
                    move || state.muted.get(),
                    false,
                    move || state.toggle_mute(),
                ))
                .child(
                    lb_slider()
                        .flex_1()
                        .min(0.0)
                        .max(150.0)
                        .step(1.0)
                        .marks(vec![100.0.into()])
                        .bubble(SliderBubble::Auto)
                        .format_value(Some(SliderFormat::new(|v| {
                            format!("{}%", v.round() as i32).into()
                        })))
                        .accessibility_label(Some(SharedString::from(state.t("Volume"))))
                        .value(move || Some(SliderValue::Single(state.volume.get())))
                        .on_change(move |v: &SliderValue| state.set_volume(v.start()))
                        .on_change_end(move |_: &SliderValue| state.persist_settings_only()),
                ),
        )
}

/// Anchored Tracks (`sub` / `audio` / `video`) `DropdownMenu` with radio selection.
pub fn tracks_menu_dropdown(
    state: CineState,
    kind: &'static str,
    which: ActivePopover,
    trigger_el: impl IntoElement,
) -> DropdownMenuElement {
    let prop_name = match kind {
        "sub" => "sid",
        "audio" => "aid",
        _ => "vid",
    };

    dropdown_menu()
        .open(move || Some(state.active_popover.get() == which))
        .placement(Placement::Top)
        .align(Align::Start)
        .content_class(Some(SharedString::from("w-64")))
        .on_open_change(move |e: &DropdownMenuEvent| {
            if let DropdownMenuEvent::OpenChange(open, _) = e {
                sync_popover_open(state, which, *open);
            }
        })
        .trigger(trigger_el)
        .child(dynamic(move || {
            let selected_id = match kind {
                "sub" => state.selected_sid.get(),
                "audio" => state.selected_aid.get(),
                _ => state.selected_vid.get(),
            };
            let current_val = if selected_id == "0" {
                "no".to_owned()
            } else {
                selected_id
            };
            let lang = state.lang.get();
            let tracks: Vec<_> = state
                .tracks
                .get()
                .into_iter()
                .filter(|t| t.track_type == kind && !t.albumart)
                .collect();

            let mut container = view().flex().flex_col();

            if kind == "sub" {
                container = container
                    .child(
                        dropdown_menu_item()
                            .on_select(move || state.prompt_add_subtitle())
                            .child(state.t("Add Subtitle Track")),
                    )
                    .child(dropdown_menu_separator());
            } else if kind == "audio" {
                container = container
                    .child(
                        dropdown_menu_item()
                            .on_select(move || state.prompt_add_audio())
                            .child(state.t("Add Audio Track")),
                    )
                    .child(dropdown_menu_separator());
            }

            let mut group = dropdown_menu_radio_group()
                .value(current_val)
                .on_change(move |val: &SharedString| {
                    state.send_mpv(
                        "set_track",
                        json!({ "prop": prop_name, "value": val.as_str() }),
                    );
                    state.close_popups();
                });

            if kind == "sub" || kind == "audio" {
                group = group.child(
                    dropdown_menu_radio_item()
                        .value("no")
                        .child(state.t("None")),
                );
            }

            for tr in &tracks {
                let id_str = tr.id.to_string();
                let label = tr.display_label(lang);
                group = group.child(dropdown_menu_radio_item().value(id_str).child(label));
            }

            container.child(group).into_element()
        }))
}

/// Anchored Chapters & Editions `DropdownMenu` with radio selection.
pub fn chapters_menu_dropdown(
    state: CineState,
    trigger_el: impl IntoElement,
) -> DropdownMenuElement {
    dropdown_menu()
        .open(move || Some(state.active_popover.get() == ActivePopover::Chapters))
        .placement(Placement::Top)
        .align(Align::Start)
        .content_class(Some(SharedString::from("w-72")))
        .on_open_change(move |e: &DropdownMenuEvent| {
            if let DropdownMenuEvent::OpenChange(open, _) = e {
                sync_popover_open(state, ActivePopover::Chapters, *open);
            }
        })
        .trigger(trigger_el)
        .child(dynamic(move || {
            let cur_ch = state.current_chapter.get();
            let chapters = state.chapters.get();
            let editions = state.editions.get();
            let cur_ed = state.current_edition.get();
            let has_editions = editions.len() > 1;

            let mut container = view().flex().flex_col();

            if has_editions {
                let mut ed_group = dropdown_menu_radio_group()
                    .value(cur_ed.to_string())
                    .on_change(move |val: &SharedString| {
                        if let Ok(id) = val.parse::<i64>() {
                            state.send_mpv("set_edition", json!({ "id": id }));
                            state.close_popups();
                        }
                    });
                for ed in &editions {
                    ed_group = ed_group.child(
                        dropdown_menu_radio_item()
                            .value(ed.id.to_string())
                            .child(ed.title.clone()),
                    );
                }
                container = container.child(ed_group);
                if !chapters.is_empty() {
                    container = container.child(dropdown_menu_separator());
                }
            }

            if chapters.is_empty() && !has_editions {
                container = container.child(
                    view().px(px(12.0)).py(px(8.0)).child(
                        text(state.t("No Chapters"))
                            .text_size(px(13.0))
                            .text_color(rgb(TEXT_MUTED).to_hsla()),
                    ),
                );
            } else if !chapters.is_empty() {
                let mut ch_group = dropdown_menu_radio_group()
                    .value(cur_ch.to_string())
                    .on_change(move |val: &SharedString| {
                        if let Ok(idx) = val.parse::<i64>() {
                            state.send_mpv("set_chapter", json!({ "index": idx }));
                            state.close_popups();
                        }
                    });
                for ch in &chapters {
                    ch_group = ch_group.child(
                        dropdown_menu_radio_item()
                            .value(ch.index.to_string())
                            .child(ch.title.clone()),
                    );
                }
                container = container.child(ch_group);
            }

            container.into_element()
        }))
}

/// Anchored Video Options `Popover` attached directly to the Options button.
pub fn options_popover_anchor(state: CineState, trigger_el: impl IntoElement) -> PopoverElement {
    popover()
        .open(move || Some(state.active_popover.get() == ActivePopover::Options))
        .placement(Placement::Top)
        .align(Align::End)
        .style(|s| s.w(px(314.0)).p(px(0.0)))
        .on_open_change(move |e: &PopoverEvent| {
            if let PopoverEvent::OpenChange(open, _) = e {
                sync_popover_open(state, ActivePopover::Options, *open);
            }
        })
        .trigger(trigger_el)
        .child(options_panel(state))
}
