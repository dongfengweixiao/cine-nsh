//! Floating popovers anchored to the OSD header and bottom playback bar.

use nsh_base::{SliderValue, slider};
use nsh_core::prelude::*;
use serde_json::json;

use crate::{
    state::{ActiveModal, ActivePopover, CineState},
    ui::{
        components::{menu_action_row, menu_radio_row, osd_toggle_button, popover_card},
        icons::{Icon, icon},
        options_panel::options_panel,
        theme::{TEXT_MUTED, c_rgb, c_rgba, separator_line},
    },
};

/// Renders whichever floating popover is currently active (`ActivePopover`),
/// anchored above/below its corresponding button.
pub fn active_popover_layer(state: CineState) -> AnyElement {
    dynamic(move || match state.active_popover.get() {
        ActivePopover::None => view().into_element(),
        ActivePopover::OpenMenu => positioned_top_left(open_menu_popover(state)).into_element(),
        ActivePopover::MainMenu => positioned_top_right(main_menu_popover(state)).into_element(),
        ActivePopover::Volume => {
            positioned_bottom_at(112.0, volume_popover(state)).into_element()
        }
        ActivePopover::Subtitles => {
            positioned_bottom_at(148.0, tracks_popover(state, "sub")).into_element()
        }
        ActivePopover::AudioTracks => {
            positioned_bottom_at(186.0, tracks_popover(state, "audio")).into_element()
        }
        ActivePopover::VideoTracks => {
            positioned_bottom_at(224.0, tracks_popover(state, "video")).into_element()
        }
        ActivePopover::Chapters => {
            let x = if state.video_track_count() > 1 {
                262.0
            } else {
                224.0
            };
            positioned_bottom_at(x, chapters_popover(state)).into_element()
        }
        ActivePopover::Options => positioned_bottom_right(options_panel(state)).into_element(),
    })
}

fn positioned_top_left(card: View) -> View {
    view()
        .absolute()
        .top(px(48.0))
        .left(px(10.0))
        .z_index(40)
        .child(card)
}

fn positioned_top_right(card: View) -> View {
    view()
        .absolute()
        .top(px(48.0))
        .right(px(12.0))
        .z_index(40)
        .child(card)
}

fn positioned_bottom_at(anchor_x: f32, card: View) -> View {
    let win_w = window().width.0.max(332.0);
    let left = (anchor_x - 36.0).clamp(12.0, (win_w - 280.0).max(12.0));
    view()
        .absolute()
        .bottom(px(86.0))
        .left(px(left))
        .z_index(40)
        .child(card)
}

fn positioned_bottom_right(card: View) -> View {
    view()
        .absolute()
        .bottom(px(86.0))
        .right(px(16.0))
        .z_index(40)
        .child(card)
}

fn open_menu_popover(state: CineState) -> View {
    popover_card(228.0)
        .child(menu_action_row(
            state.t("Open Files"),
            Some("Ctrl+O"),
            false,
            move || state.prompt_open_files(false),
        ))
        .child(menu_action_row(
            state.t("Open Folder"),
            Some("Ctrl+I"),
            false,
            move || state.prompt_open_folder(false),
        ))
        .child(menu_action_row(
            state.t("Open URL"),
            Some("Ctrl+U"),
            false,
            move || state.open_modal(ActiveModal::OpenUrl { append: false }),
        ))
        .child(view().py(px(3.0)).child(separator_line()))
        .child(menu_action_row(
            state.t("Add Files"),
            Some("Shift+Ctrl+O"),
            false,
            move || state.prompt_open_files(true),
        ))
        .child(menu_action_row(
            state.t("Add Folder"),
            Some("Shift+Ctrl+I"),
            false,
            move || state.prompt_open_folder(true),
        ))
        .child(menu_action_row(
            state.t("Add URL"),
            Some("Shift+Ctrl+U"),
            false,
            move || state.open_modal(ActiveModal::OpenUrl { append: true }),
        ))
        .child(view().py(px(3.0)).child(separator_line()))
        .child(menu_action_row(
            state.t("Add Subtitle Track"),
            None,
            false,
            move || state.prompt_add_subtitle(),
        ))
        .child(menu_action_row(
            state.t("Add Audio Track"),
            None,
            false,
            move || state.prompt_add_audio(),
        ))
        .child(view().py(px(3.0)).child(separator_line()))
        .child(menu_action_row(
            state.t("Watch History"),
            Some("Ctrl+H"),
            false,
            move || state.open_modal(ActiveModal::History),
        ))
}

fn main_menu_popover(state: CineState) -> View {
    popover_card(234.0)
        .child(menu_action_row(
            state.t("New Window"),
            Some("Ctrl+N"),
            false,
            move || state.spawn_new_window(),
        ))
        .child(menu_action_row(
            state.t("Preferences"),
            Some("Ctrl+,"),
            false,
            move || state.open_modal(ActiveModal::Preferences),
        ))
        .child(menu_action_row(
            state.t("Keyboard Shortcuts"),
            Some("Ctrl+?"),
            false,
            move || state.open_modal(ActiveModal::Shortcuts),
        ))
        .child(menu_action_row(
            state.t("About Cine H"),
            None,
            false,
            move || state.open_modal(ActiveModal::About),
        ))
        .child(view().py(px(3.0)).child(separator_line()))
        .child(menu_action_row(
            state.t("Clear Session and Stop"),
            None,
            false,
            move || state.save_session(true),
        ))
        .child(view().py(px(3.0)).child(separator_line()))
        .child(menu_action_row(
            state.t("Save Session"),
            Some("Shift+Ctrl+S"),
            false,
            move || state.save_session(false),
        ))
        .child(menu_action_row(
            state.t("Save Session and Close"),
            Some("Shift+Q"),
            false,
            move || state.save_session_and_close(),
        ))
}

fn volume_popover(state: CineState) -> View {
    popover_card(244.0)
        .px(px(10.0))
        .py(px(8.0))
        .on_wheel(move |e: &WheelEvent| {
            let dy = e.delta.points(px(20.0)).y.0;
            if dy.abs() > 0.01 {
                state.add_volume(if dy < 0.0 { 5.0 } else { -5.0 });
            }
        })
        .child(
            view()
                .w_full()
                .flex()
                .flex_row()
                .items_center()
                .gap(px(8.0))
                .child(osd_toggle_button(
                    icon(Icon::VolMute, 16.0),
                    state.t("Mute/Unmute"),
                    move || state.muted.get(),
                    false,
                    move || state.toggle_mute(),
                ))
                .child(
                    view()
                        .relative()
                        .flex_1()
                        .h(px(32.0))
                        .flex()
                        .items_center()
                        // 100% mark at 100/150 = 66.7% underneath slider
                        .child(
                            view()
                                .absolute()
                                .bottom(px(3.0))
                                .left(px(118.0))
                                .w(px(2.0))
                                .h(px(4.0))
                                .rounded_full()
                                .bg(c_rgba(0xFFFFFF, 0.85))
                                .pointer_events(PointerEvents::None),
                        )
                        .child(
                            slider()
                                .w_full()
                                .min(0.0)
                                .max(150.0)
                                .step(1.0)
                                .value(move || Some(SliderValue::Single(state.volume.get())))
                                .accessibility_label(Some(SharedString::from(state.t("Volume"))))
                                .track_class(Some(SharedString::from(
                                    "h-7 w-full flex items-center cursor-pointer",
                                )))
                                .indicator_class(Some(SharedString::from(
                                    "h-1 w-full rounded-full bg-white/30",
                                )))
                                .range_class(Some(SharedString::from("rounded-full bg-white")))
                                .thumb_class(Some(SharedString::from(
                                    "size-4 rounded-full bg-white",
                                )))
                                .on_change(move |v: &SliderValue| state.set_volume(v.start())),
                        ),
                ),
        )
}

fn tracks_popover(state: CineState, kind: &'static str) -> View {
    let prop_name = match kind {
        "sub" => "sid",
        "audio" => "aid",
        _ => "vid",
    };

    let selected_id = match kind {
        "sub" => state.selected_sid.get(),
        "audio" => state.selected_aid.get(),
        _ => state.selected_vid.get(),
    };

    let lang = state.lang.get();
    let tracks: Vec<_> = state
        .tracks
        .get()
        .into_iter()
        .filter(|t| t.track_type == kind && !t.albumart)
        .collect();

    let mut list = view().w_full().flex().flex_col().gap(px(2.0));

    if kind == "sub" {
        list = list.child(menu_action_row(
            state.t("Add Subtitle Track"),
            None,
            true,
            move || state.prompt_add_subtitle(),
        ));
    } else if kind == "audio" {
        list = list.child(menu_action_row(
            state.t("Add Audio Track"),
            None,
            true,
            move || state.prompt_add_audio(),
        ));
    }

    if kind == "sub" || kind == "audio" {
        let none_selected = selected_id == "no" || selected_id == "0";
        list = list.child(menu_radio_row(state.t("None"), none_selected, move || {
            state.send_mpv("set_track", json!({ "prop": prop_name, "value": "no" }));
            state.close_popups();
        }));
    }

    for tr in &tracks {
        let id_str = tr.id.to_string();
        let is_sel = tr.selected || selected_id == id_str;
        let label = tr.display_label(lang);
        let val_for_click = id_str.clone();
        list = list.child(menu_radio_row(label, is_sel, move || {
            state.send_mpv(
                "set_track",
                json!({ "prop": prop_name, "value": val_for_click }),
            );
            state.close_popups();
        }));
    }

    let extra_rows = match kind {
        "sub" | "audio" => 2,
        _ => 0,
    };
    let total_rows = (tracks.len() + extra_rows).max(1);
    let desired_h = (16.0 + total_rows as f32 * 34.0).clamp(52.0, 390.0);

    popover_card(260.0)
        .h(move || px(desired_h.min((window().height.0 - 130.0).max(80.0))))
        .child(scroll().flex_1().child(list))
}

fn chapters_popover(state: CineState) -> View {
    let cur_ch = state.current_chapter.get();
    let chapters = state.chapters.get();
    let editions = state.editions.get();
    let cur_ed = state.current_edition.get();
    let has_editions = editions.len() > 1;

    let mut list = view().w_full().flex().flex_col().gap(px(2.0));

    if has_editions {
        for ed in &editions {
            let id = ed.id;
            list = list.child(menu_radio_row(ed.title.clone(), cur_ed == id, move || {
                state.send_mpv("set_edition", json!({ "id": id }));
                state.close_popups();
            }));
        }
        if !chapters.is_empty() {
            list = list.child(view().py(px(3.0)).child(separator_line()));
        }
    }

    if chapters.is_empty() && !has_editions {
        list = list.child(
            view().px(px(12.0)).py(px(8.0)).child(
                text(state.t("No Chapters"))
                    .text_size(px(13.0))
                    .text_color(c_rgb(TEXT_MUTED)),
            ),
        );
    } else {
        for ch in &chapters {
            let idx = ch.index;
            list = list.child(menu_radio_row(ch.title.clone(), cur_ch == idx, move || {
                state.send_mpv("set_chapter", json!({ "index": idx }));
                state.close_popups();
            }));
        }
    }

    let total_rows = (chapters.len() + if has_editions { editions.len() } else { 0 }).max(1);
    let desired_h = (16.0 + total_rows as f32 * 34.0).clamp(52.0, 390.0);

    popover_card(276.0)
        .h(move || px(desired_h.min((window().height.0 - 130.0).max(80.0))))
        .child(scroll().flex_1().child(list))
}
