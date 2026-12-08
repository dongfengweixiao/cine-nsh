//! Top OSD HeaderBar, Bottom OSD Controls Bar, seek slider, and track/chapter/volume popovers.

use nsh_base::{SliderValue, slider, title_bar};
use nsh_core::prelude::*;
use serde_json::json;

use crate::{
    config::{LoopMode, format_time},
    state::{ActiveModal, ActivePopover, CineState},
    ui::{
        icons::{Icon, icon},
        options_panel::options_panel,
        theme::{
            TEXT_MUTED, TEXT_PRIMARY, TEXT_SECONDARY, c_rgb, c_rgba, menu_action_row,
            osd_icon_button, popover_card, separator_line,
        },
    },
};

/// Custom client-side OSD title bar using `nsh_base::title_bar()`.
///
/// Aligns with original Cine's `Adw.HeaderBar`:
/// - Hides the OS title bar and floats directly over the start page or video.
/// - Automatically reserves left/right space for native GTK `WindowControls` (close/min/max).
/// - Supports window dragging and double-click maximize via `TitleBar`.
/// - Completely transparent on the start page; soft top-down dark gradient while playing.
pub fn osd_header_bar(state: CineState) -> impl IntoElement {
    title_bar()
        .w_full()
        .h(px(46.0))
        .bg_linear_to_b()
        .gradient_from(move || {
            if state.idle.get() {
                c_rgba(0x000000, 0.0)
            } else {
                c_rgba(0x000000, 0.45)
            }
        })
        .gradient_to(c_rgba(0x000000, 0.0))
        .child(
            view()
                .w_full()
                .h(px(46.0))
                .px(px(10.0))
                .flex()
                .flex_row()
                .items_center()
                .justify_between()
                .gap(px(10.0))
                // Left: Open menu button (visible when playing)
                .child(
                    view()
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap(px(6.0))
                        .child(when(
                            move || !state.idle.get(),
                            move || {
                                view()
                                    .px(px(10.0))
                                    .py(px(6.0))
                                    .rounded_lg()
                                    .bg(move || {
                                        if state.active_popover.get() == ActivePopover::OpenMenu {
                                            c_rgba(0xFFFFFF, 0.22)
                                        } else {
                                            c_rgba(0xFFFFFF, 0.0)
                                        }
                                    })
                                    .hover(|s| s.bg(c_rgba(0xFFFFFF, 0.16)))
                                    .flex()
                                    .flex_row()
                                    .items_center()
                                    .gap(px(4.0))
                                    .cursor_pointer()
                                    .role(AccessibilityRole::Button)
                                    .label(state.t("Open"))
                                    .on_press(move |_: &PressEvent| {
                                        state.toggle_popover(ActivePopover::OpenMenu);
                                    })
                                    .child(
                                        text(move || format!("{} ▾", state.t("Open")))
                                            .text_size(px(14.0))
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .text_color(c_rgb(0xFFFFFF)),
                                    )
                            },
                        )),
                )
                // Center: Window / media title (draggable region inherited from TitleBar)
                .child(
                    view()
                        .flex_1()
                        .flex()
                        .items_center()
                        .justify_center()
                        .overflow_hidden()
                        .child(
                            text(move || {
                                if state.idle.get() {
                                    String::new()
                                } else {
                                    state.title.get()
                                }
                            })
                            .text_size(px(14.0))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(c_rgb(0xFFFFFF))
                            .truncate(),
                        ),
                )
                // Right: Main Menu button (sits cleanly beside native GTK WindowControls)
                .child(osd_icon_button(
                    icon(Icon::Menu, 17.0),
                    state.t("Main Menu"),
                    move || state.active_popover.get() == ActivePopover::MainMenu,
                    move || state.toggle_popover(ActivePopover::MainMenu),
                )),
        )
}

/// Floating bottom playback controls & seek bar matching `window.blp`'s `controls_box`
/// and `style.css`'s soft bottom-up OSD gradient.
pub fn osd_controls_bar(state: CineState) -> View {
    view()
        .w_full()
        .px(px(16.0))
        .pt(px(28.0))
        .pb(px(12.0))
        .bg_linear_to_t()
        .gradient_from(c_rgba(0x000000, 0.54))
        .gradient_via(c_rgba(0x000000, 0.24))
        .gradient_to(c_rgba(0x000000, 0.0))
        .flex()
        .flex_col()
        .gap(px(6.0))
        .on_press(|_: &PressEvent| {})
        // Row 1: Action buttons
        .child(
            view()
                .w_full()
                .flex()
                .flex_row()
                .items_center()
                .justify_between()
                .gap(px(6.0))
                // Left transport & track buttons
                .child(
                    view()
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap(px(4.0))
                        .child(
                            osd_icon_button(
                                icon(Icon::Prev, 18.0),
                                state.t("Previous"),
                                false,
                                move || {
                                    state.playlist_prev();
                                },
                            )
                            .opacity(move || if state.can_go_prev() { 1.0_f32 } else { 0.38_f32 }),
                        )
                        .child(osd_icon_button(
                            dynamic(move || {
                                if state.paused.get() || state.eof.get() {
                                    icon(Icon::Play, 19.0)
                                } else {
                                    icon(Icon::Pause, 19.0)
                                }
                            }),
                            state.t("Play/Pause"),
                            false,
                            move || state.toggle_pause(),
                        ))
                        .child(
                            osd_icon_button(
                                icon(Icon::Next, 18.0),
                                state.t("Next"),
                                false,
                                move || {
                                    state.playlist_next();
                                },
                            )
                            .opacity(move || if state.can_go_next() { 1.0_f32 } else { 0.38_f32 }),
                        )
                        .child(osd_icon_button(
                            dynamic(move || {
                                let muted = state.muted.get();
                                let vol = state.volume.get();
                                let ic = if muted || vol <= 0.1 {
                                    Icon::VolMute
                                } else if vol < 35.0 {
                                    Icon::VolLow
                                } else if vol < 70.0 {
                                    Icon::VolMid
                                } else if vol <= 100.0 {
                                    Icon::VolMax
                                } else {
                                    Icon::VolOver
                                };
                                icon(ic, 18.0)
                            }),
                            state.t("Volume"),
                            move || state.active_popover.get() == ActivePopover::Volume,
                            move || state.toggle_popover(ActivePopover::Volume),
                        ))
                        .child(osd_icon_button(
                            dynamic(move || {
                                let off = !state.sub_visible.get()
                                    || state.selected_sid.get() == "no";
                                icon(if off { Icon::SubsOff } else { Icon::Subs }, 18.0)
                            }),
                            state.t("Subtitles"),
                            move || state.active_popover.get() == ActivePopover::Subtitles,
                            move || state.toggle_popover(ActivePopover::Subtitles),
                        ))
                        .child(osd_icon_button(
                            dynamic(move || {
                                let off = state.selected_aid.get() == "no";
                                icon(if off { Icon::AudioOff } else { Icon::Audio }, 18.0)
                            }),
                            state.t("Audio"),
                            move || state.active_popover.get() == ActivePopover::AudioTracks,
                            move || state.toggle_popover(ActivePopover::AudioTracks),
                        ))
                        .child(osd_icon_button(
                            icon(Icon::Video, 18.0),
                            state.t("Video"),
                            move || state.active_popover.get() == ActivePopover::VideoTracks,
                            move || state.toggle_popover(ActivePopover::VideoTracks),
                        ))
                        .child(when(
                            move || !state.chapters.get().is_empty(),
                            move || {
                                osd_icon_button(
                                    icon(Icon::Chapters, 18.0),
                                    state.t("Chapters"),
                                    move || {
                                        state.active_popover.get() == ActivePopover::Chapters
                                    },
                                    move || state.toggle_popover(ActivePopover::Chapters),
                                )
                            },
                        )),
                )
                // Right playlist, loop, options, fullscreen buttons
                .child(
                    view()
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap(px(4.0))
                        .child(when(
                            move || state.playlist_count.get() > 1,
                            move || {
                                osd_icon_button(
                                    icon(Icon::Shuffle, 17.0),
                                    state.t("Shuffle Playlist"),
                                    move || state.shuffle.get(),
                                    move || state.toggle_shuffle(),
                                )
                            },
                        ))
                        .child(osd_icon_button(
                            icon(Icon::AbLoop, 17.0),
                            state.t("Set/Clear A-B Loop Points"),
                            move || state.ab_loop_a.get() || state.ab_loop_b.get(),
                            move || state.toggle_ab_loop(),
                        ))
                        .child(osd_icon_button(
                            dynamic(move || {
                                let ic = match state.loop_mode.get() {
                                    LoopMode::File => Icon::RepeatFile,
                                    LoopMode::Off | LoopMode::Playlist => Icon::Repeat,
                                };
                                icon(ic, 17.0)
                            }),
                            state.t("Loop"),
                            move || state.loop_mode.get() != LoopMode::Off,
                            move || state.cycle_loop(),
                        ))
                        .child(osd_icon_button(
                            icon(Icon::Playlist, 17.0),
                            state.t("Playlist"),
                            move || state.active_modal.get() == ActiveModal::Playlist,
                            move || state.toggle_playlist_modal(),
                        ))
                        .child(osd_icon_button(
                            icon(Icon::Options, 17.0),
                            state.t("Options"),
                            move || state.active_popover.get() == ActivePopover::Options,
                            move || state.toggle_popover(ActivePopover::Options),
                        ))
                        .child(osd_icon_button(
                            dynamic(move || {
                                icon(
                                    if state.fullscreen.get() {
                                        Icon::Restore
                                    } else {
                                        Icon::Fullscreen
                                    },
                                    17.0,
                                )
                            }),
                            state.t("Fullscreen"),
                            move || state.fullscreen.get(),
                            move || state.toggle_fullscreen(),
                        )),
                ),
        )
        // Row 2: Seek bar + Elapsed / Total time
        .child(
            view()
                .w_full()
                .h(px(30.0))
                .px(px(6.0))
                .flex()
                .flex_row()
                .items_center()
                .gap(px(12.0))
                .child(
                    slider()
                        .flex_1()
                        .min(0.0)
                        .max(move || state.duration.get().max(1.0))
                        .step(0.0)
                        .value(move || Some(SliderValue::Single(state.time_pos.get())))
                        .accessibility_label(Some(SharedString::from("Seek Position")))
                        .track_class(Some(SharedString::from(
                            "h-6 w-full flex items-center cursor-pointer",
                        )))
                        .indicator_class(Some(SharedString::from(
                            "h-1 w-full rounded-full bg-white/30",
                        )))
                        .range_class(Some(SharedString::from("rounded-full bg-white")))
                        .thumb_class(Some(SharedString::from("size-3.5 rounded-full bg-white")))
                        .on_change(move |v: &SliderValue| {
                            state.seeking_drag.set(true);
                            state.seek_absolute(v.start());
                        })
                        .on_change_end(move |v: &SliderValue| {
                            state.seeking_drag.set(false);
                            state.seek_absolute(v.start());
                            state.bump_osd();
                        }),
                )
                // Elapsed / Remaining button
                .child(
                    view()
                        .px(px(6.0))
                        .py(px(3.0))
                        .rounded_md()
                        .hover(|s| s.bg(c_rgba(0xFFFFFF, 0.14)))
                        .cursor_pointer()
                        .role(AccessibilityRole::Button)
                        .label("Toggle Elapsed/Remaining")
                        .on_press(move |_: &PressEvent| state.toggle_elapsed_remaining())
                        .child(
                            text(move || {
                                let pos = state.time_pos.get();
                                let dur = state.duration.get();
                                if state.show_remaining.get() && dur > 0.0 {
                                    format!("-{}", format_time((dur - pos).max(0.0)))
                                } else {
                                    format_time(pos)
                                }
                            })
                            .text_size(px(12.0))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(c_rgb(TEXT_PRIMARY)),
                        ),
                )
                .child(
                    view()
                        .w(px(1.0))
                        .h(px(12.0))
                        .bg(c_rgba(0xFFFFFF, 0.25)),
                )
                .child(
                    text(move || format_time(state.duration.get()))
                        .text_size(px(12.0))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(c_rgb(TEXT_SECONDARY)),
                ),
        )
}

/// Renders whichever floating popover is currently active (`ActivePopover`).
pub fn active_popover_layer(state: CineState) -> AnyElement {
    dynamic(move || match state.active_popover.get() {
        ActivePopover::None => view().into_element(),
        ActivePopover::OpenMenu => positioned_top_left(open_menu_popover(state)).into_element(),
        ActivePopover::MainMenu => positioned_top_right(main_menu_popover(state)).into_element(),
        ActivePopover::Volume => positioned_bottom_left(volume_popover(state)).into_element(),
        ActivePopover::Subtitles => {
            positioned_bottom_left(tracks_popover(state, "sub")).into_element()
        }
        ActivePopover::AudioTracks => {
            positioned_bottom_left(tracks_popover(state, "audio")).into_element()
        }
        ActivePopover::VideoTracks => {
            positioned_bottom_left(tracks_popover(state, "video")).into_element()
        }
        ActivePopover::Chapters => positioned_bottom_left(chapters_popover(state)).into_element(),
        ActivePopover::Options => positioned_bottom_right(options_panel(state)).into_element(),
    })
}

fn positioned_top_left(card: View) -> View {
    view()
        .absolute()
        .top(px(50.0))
        .left(px(12.0))
        .z_index(40)
        .child(card)
}

fn positioned_top_right(card: View) -> View {
    view()
        .absolute()
        .top(px(50.0))
        .right(px(12.0))
        .z_index(40)
        .child(card)
}

fn positioned_bottom_left(card: View) -> View {
    view()
        .absolute()
        .bottom(px(96.0))
        .left(px(18.0))
        .z_index(40)
        .child(card)
}

fn positioned_bottom_right(card: View) -> View {
    view()
        .absolute()
        .bottom(px(96.0))
        .right(px(18.0))
        .z_index(40)
        .child(card)
}

fn open_menu_popover(state: CineState) -> View {
    popover_card(240.0)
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
        .child(separator_line())
        .child(menu_action_row(
            state.t("Add Files"),
            Some("Ctrl+Shift+O"),
            false,
            move || state.prompt_open_files(true),
        ))
        .child(menu_action_row(
            state.t("Add Folder"),
            Some("Ctrl+Shift+I"),
            false,
            move || state.prompt_open_folder(true),
        ))
        .child(menu_action_row(
            state.t("Add URL"),
            Some("Ctrl+Shift+U"),
            false,
            move || state.open_modal(ActiveModal::OpenUrl { append: true }),
        ))
        .child(separator_line())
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
        .child(separator_line())
        .child(menu_action_row(
            state.t("Watch History"),
            Some("Ctrl+H"),
            false,
            move || state.open_modal(ActiveModal::History),
        ))
}

fn main_menu_popover(state: CineState) -> View {
    let mut card = popover_card(244.0)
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
            state.t("About Cine"),
            None,
            false,
            move || state.open_modal(ActiveModal::About),
        ));

    if !state.idle.get_untracked() {
        card = card
            .child(separator_line())
            .child(menu_action_row(
                state.t("Save Session"),
                None,
                false,
                move || state.save_session(false),
            ))
            .child(menu_action_row(
                state.t("Clear Session and Stop"),
                None,
                false,
                move || state.save_session(true),
            ));
    }

    card
}

fn volume_popover(state: CineState) -> View {
    popover_card(250.0).child(
        view()
            .w_full()
            .px(px(6.0))
            .py(px(4.0))
            .flex()
            .flex_row()
            .items_center()
            .gap(px(10.0))
            .child(osd_icon_button(
                dynamic(move || {
                    icon(
                        if state.muted.get() {
                            Icon::VolMute
                        } else {
                            Icon::VolMax
                        },
                        16.0,
                    )
                }),
                state.t("Mute/Unmute"),
                move || state.muted.get(),
                move || state.toggle_mute(),
            ))
            .child(
                slider()
                    .flex_1()
                    .min(0.0)
                    .max(150.0)
                    .step(1.0)
                    .value(move || Some(SliderValue::Single(state.volume.get())))
                    .accessibility_label(Some(SharedString::from(state.t("Volume"))))
                    .track_class(Some(SharedString::from(
                        "h-6 w-full flex items-center cursor-pointer",
                    )))
                    .indicator_class(Some(SharedString::from(
                        "h-1 w-full rounded-full bg-white/30",
                    )))
                    .range_class(Some(SharedString::from("rounded-full bg-white")))
                    .thumb_class(Some(SharedString::from("size-3.5 rounded-full bg-white")))
                    .on_change(move |v: &SliderValue| state.set_volume(v.start())),
            )
            .child(
                text(move || format!("{}%", state.volume.get().round() as i32))
                    .w(px(38.0))
                    .text_size(px(12.0))
                    .text_color(c_rgb(TEXT_SECONDARY)),
            ),
    )
}

fn tracks_popover(state: CineState, kind: &'static str) -> View {
    let (heading, prop_name) = match kind {
        "sub" => (state.t("Subtitles"), "sid"),
        "audio" => (state.t("Audio Tracks"), "aid"),
        _ => (state.t("Video Tracks"), "vid"),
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
    let track_count = tracks.len().max(1);

    let mut list = view().w_full().flex().flex_col().gap(px(2.0));

    list = list.child(menu_action_row(
        state.t("None"),
        None,
        selected_id == "no",
        move || {
            state.send_mpv("set_track", json!({ "prop": prop_name, "value": "no" }));
            state.close_popups();
        },
    ));

    if tracks.is_empty() {
        list = list.child(
            view().px(px(12.0)).py(px(8.0)).child(
                text(state.t("No tracks available"))
                    .text_size(px(12.0))
                    .text_color(c_rgb(TEXT_MUTED)),
            ),
        );
    } else {
        for tr in tracks {
            let id_str = tr.id.to_string();
            let is_sel = tr.selected || selected_id == id_str;
            let label = tr.display_label(lang);
            let val_for_click = id_str.clone();
            list = list.child(menu_action_row(label, None, is_sel, move || {
                state.send_mpv(
                    "set_track",
                    json!({ "prop": prop_name, "value": val_for_click }),
                );
                if kind == "sub" {
                    state.send_mpv(
                        "set_prop",
                        json!({ "name": "sub-visibility", "value": true }),
                    );
                }
                state.close_popups();
            }));
        }
    }

    if kind == "sub" {
        list = list.child(separator_line()).child(menu_action_row(
            state.t("Add Subtitle Track…"),
            None,
            false,
            move || state.prompt_add_subtitle(),
        ));
    } else if kind == "audio" {
        list = list.child(separator_line()).child(menu_action_row(
            state.t("Add Audio Track…"),
            None,
            false,
            move || state.prompt_add_audio(),
        ));
    }

    let row_count = track_count + if kind == "sub" || kind == "audio" { 2 } else { 1 };
    let desired_h = (56.0 + row_count as f32 * 36.0).clamp(110.0, 360.0);

    popover_card(290.0)
        .h(move || px(desired_h.min((window().height.0 - 150.0).max(120.0))))
        .child(
            view().px(px(10.0)).py(px(4.0)).child(
                text(heading)
                    .text_size(px(12.0))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(c_rgb(TEXT_SECONDARY)),
            ),
        )
        .child(separator_line())
        .child(scroll().flex_1().child(list))
}

fn chapters_popover(state: CineState) -> View {
    let cur = state.current_chapter.get();
    let chapters = state.chapters.get();
    let desired_h = (56.0 + chapters.len() as f32 * 36.0).clamp(110.0, 360.0);

    let mut list = view().w_full().flex().flex_col().gap(px(2.0));
    for ch in chapters {
        let idx = ch.index;
        let label = format!("{}  ({})", ch.title, format_time(ch.time));
        list = list.child(menu_action_row(label, None, cur == idx, move || {
            state.send_mpv("set_chapter", json!({ "index": idx }));
            state.close_popups();
        }));
    }

    popover_card(300.0)
        .h(move || px(desired_h.min((window().height.0 - 150.0).max(120.0))))
        .child(
            view().px(px(10.0)).py(px(4.0)).child(
                text(state.t("Chapters"))
                    .text_size(px(12.0))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(c_rgb(TEXT_SECONDARY)),
            ),
        )
        .child(separator_line())
        .child(scroll().flex_1().child(list))
}
