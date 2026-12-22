//! Bottom OSD playback controls bar, seek slider with chapter/A-B marks, and hover preview.

use nsh_base::{SliderValue, slider};
use nsh_core::prelude::*;
use serde_json::json;

use crate::{
    config::{LoopMode, format_time},
    mpv_component::THUMB_COMPONENT_NAME,
    state::{ActiveModal, ActivePopover, CineState},
    ui::{
        components::{osd_icon_button, osd_toggle_button},
        controls::popovers::{
            chapters_menu_dropdown, options_popover_anchor, tracks_menu_dropdown,
            volume_popover_anchor,
        },
        icons::{Icon, icon, icon_reactive, icon_reactive_tinted},
        theme::{
            ACCENT_STANDALONE, TEXT_PRIMARY, c_rgb, c_rgba, drop_shadow, popover_bg,
        },
    },
};

/// Floating bottom playback controls & seek bar with responsive multi-row wrapping.
pub fn osd_controls_bar(state: CineState) -> View {
    let seek_ref = element_ref();

    view()
        .relative()
        .w_full()
        .px(px(13.0))
        .pt(px(26.0))
        .pb(px(6.0))
        .bg_linear_to_t()
        .gradient_from(c_rgba(0x000000, 0.56))
        .gradient_via(c_rgba(0x000000, 0.24))
        .gradient_to(c_rgba(0x000000, 0.0))
        .flex()
        .flex_col()
        .gap(px(4.0))
        .on_mouse_enter(move |_: &MouseEvent| {
            state.osd_hovered.set(true);
            state.osd_visible.set(true);
        })
        .on_mouse_leave(move |_: &MouseEvent| {
            state.osd_hovered.set(false);
            state.seek_hover_ratio.set(None);
            if !state.idle.get_untracked() {
                state.bump_osd();
            }
        })
        .on_press(|_: &PressEvent| {})
        // Row 1: Responsive action buttons (wrap-reverse under 566px breakpoint)
        .child(dynamic(move || {
            let win_w = window().width.0;
            let show_video = state.video_track_count() > 1;
            let show_chapters = state.has_chapters_or_editions();
            let show_shuffle = state.playlist_count.get() > 1;

            let left_buttons = build_left_control_buttons(state, show_video, show_chapters);
            let right_buttons = build_right_control_buttons(state, show_shuffle);

            let avail_w = (win_w - 26.0).max(200.0);
            let total_count = left_buttons.len() + right_buttons.len();
            let single_row_needed =
                (total_count as f32) * 34.0 + (total_count.saturating_sub(1) as f32) * 4.0 + 12.0;

            if win_w >= 566.0 && single_row_needed <= avail_w {
                let mut left_row = view().flex().flex_row().items_center().gap(px(4.0));
                for btn in left_buttons {
                    left_row = left_row.child(btn);
                }
                let mut right_row = view().flex().flex_row().items_center().gap(px(4.0));
                for btn in right_buttons {
                    right_row = right_row.child(btn);
                }
                view()
                    .w_full()
                    .flex()
                    .flex_row()
                    .items_center()
                    .justify_between()
                    .gap(px(4.0))
                    .child(left_row)
                    .child(right_row)
                    .into_element()
            } else {
                let mut all_buttons = left_buttons;
                all_buttons.extend(right_buttons);
                let row_sizes = compute_wrapped_control_row_sizes(all_buttons.len(), avail_w);
                let mut rows: Vec<Vec<AnyElement>> = Vec::with_capacity(row_sizes.len());
                let mut iter = all_buttons.into_iter();
                for sz in row_sizes {
                    rows.push(iter.by_ref().take(sz).collect());
                }
                // `wrap-reverse`: overflow rows render above the primary transport row.
                rows.reverse();

                let mut stack = view().w_full().flex().flex_col().gap(px(5.0));
                for row_items in rows {
                    let single = row_items.len() <= 1;
                    let mut row = view()
                        .w_full()
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap(px(2.0));
                    row = if single {
                        row.justify_center()
                    } else {
                        row.justify_between()
                    };
                    for btn in row_items {
                        row = row.child(btn);
                    }
                    stack = stack.child(row);
                }
                stack.into_element()
            }
        }))
        // Row 2: Seek bar (+ chapter & A-B marks) + Elapsed / Total time
        .child(
            view()
                .w_full()
                .h(px(37.0))
                .pl(px(5.0))
                .pr(px(7.0))
                .flex()
                .flex_row()
                .items_center()
                .gap(px(10.0))
                .child(
                    view()
                        .element_ref(&seek_ref)
                        .relative()
                        .flex_1()
                        .h(px(28.0))
                        .flex()
                        .items_center()
                        .on_layout(move |bounds: &Bounds<Points>| {
                            if bounds.size.width.0 > 20.0 {
                                state.seek_bar_width.set(bounds.size.width.0);
                            }
                        })
                        .on_mouse_enter(move |_: &MouseEvent| {
                            let sref = seek_ref;
                            spawn(async move {
                                if let Some(m) = sref.measure().await
                                    && m.frame.size.width.0 > 20.0
                                {
                                    state.seek_bar_width.set(m.frame.size.width.0);
                                }
                            });
                        })
                        .on_mouse_move(move |e: &MouseEvent| {
                            let dur = state.duration.get_untracked();
                            if dur <= 0.0 {
                                state.seek_hover_ratio.set(None);
                                return;
                            }
                            let bar_w = state.seek_bar_width.get_untracked().max(1.0);
                            let ratio = f64::from((e.position.x.0 / bar_w).clamp(0.0, 1.0));
                            state.seek_hover_ratio.set(Some(ratio));
                            state.seek_hover_time.set(ratio * dur);
                        })
                        .on_mouse_leave(move |_: &MouseEvent| {
                            state.seek_hover_ratio.set(None);
                        })
                        .on_mouse_up(move |e: &MouseEvent| {
                            if e.button == Some(MouseButton::Middle) {
                                let hover_t = state.seek_hover_time.get_untracked();
                                if let Some((_, ch_time)) = state.chapter_title_at(hover_t) {
                                    state.seek_absolute(ch_time);
                                }
                            }
                        })
                        .on_wheel(move |e: &WheelEvent| {
                            if e.modifiers.ctrl {
                                return;
                            }
                            let dur = state.duration.get_untracked();
                            if dur <= 0.0 {
                                return;
                            }
                            let dy = e.delta.points(px(20.0)).y.0;
                            if dy.abs() > 0.01 {
                                let cur = state.time_pos.get_untracked();
                                let step = if dy < 0.0 { 5.0 } else { -5.0 };
                                state.seek_absolute((cur + step).clamp(0.0, dur));
                            }
                        })
                        .child(seek_marks_overlay(state))
                        .child(
                            slider()
                                .w_full()
                                .min(0.0)
                                .max(move || state.duration.get().max(1.0))
                                .step(0.0)
                                .value(move || Some(SliderValue::Single(state.time_pos.get())))
                                .accessibility_label(Some(SharedString::from("Seek Position")))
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
                                .on_change(move |v: &SliderValue| {
                                    if !state.seeking_drag.get_untracked() {
                                        let was_playing = !state.paused.get_untracked();
                                        state.seek_drag_was_playing.set(was_playing);
                                        if was_playing {
                                            state.send_mpv("set_pause", json!({ "paused": true }));
                                        }
                                        state.seeking_drag.set(true);
                                    }
                                    state.seek_absolute(v.start());
                                })
                                .on_change_end(move |v: &SliderValue| {
                                    state.seeking_drag.set(false);
                                    state.seek_absolute(v.start());
                                    if state.seek_drag_was_playing.get_untracked() {
                                        state.seek_drag_was_playing.set(false);
                                        state.send_mpv("set_pause", json!({ "paused": false }));
                                    }
                                    state.bump_osd();
                                }),
                        ),
                )
                // Elapsed / Remaining toggle button
                .child(
                    nsh_longbridge::button()
                        .variant(nsh_longbridge::ButtonVariant::Ghost)
                        .accessibility_label(Some(SharedString::from(
                            state.t("Toggle Elapsed/Remaining"),
                        )))
                        .px(px(6.0))
                        .py(px(4.0))
                        .h(px(28.0))
                        .rounded_full()
                        .hover(|s| s.bg(c_rgba(0xFFFFFF, 0.16)))
                        .on_press(move |_: &_| state.toggle_elapsed_remaining())
                        .child(
                            text(move || {
                                let pos = state.time_pos.get();
                                let dur = state.duration.get();
                                if state.show_remaining.get() && dur > 0.0 {
                                    format!("\u{2212}{}", format_time((dur - pos).max(0.0)))
                                } else {
                                    format_time(pos)
                                }
                            })
                            .text_size(px(14.0))
                            .font_weight(FontWeight::BOLD)
                            .text_color(c_rgb(0xFFFFFF)),
                        ),
                )
                // Time separator
                .child(
                    view()
                        .w(px(2.0))
                        .h(px(16.0))
                        .rounded_full()
                        .bg(c_rgba(0xDDDDDD, 0.40)),
                )
                // Total duration
                .child(
                    text(move || format_time(state.duration.get()))
                        .text_size(px(14.0))
                        .font_weight(FontWeight::BOLD)
                        .text_color(c_rgb(0xFFFFFF)),
                ),
        )
}

/// Computes row item counts for wrapping control buttons (`34px` buttons + `2px` spacing).
pub(crate) fn compute_wrapped_control_row_sizes(total: usize, avail_w: f32) -> Vec<usize> {
    if total == 0 {
        return Vec::new();
    }
    let per_row = (((avail_w + 2.0) / 36.0).floor() as usize).clamp(1, total);
    let mut sizes = Vec::new();
    let mut rem = total;
    while rem > 0 {
        let take = rem.min(per_row);
        sizes.push(take);
        rem -= take;
    }
    sizes
}

fn build_left_control_buttons(
    state: CineState,
    show_video: bool,
    show_chapters: bool,
) -> Vec<AnyElement> {
    let volume_btn = osd_icon_button(
        icon_reactive_tinted(
            move || {
                let muted = state.muted.get();
                let vol = state.volume.get();
                if muted || vol <= 0.1 {
                    Icon::VolMute
                } else if vol < 33.0 {
                    Icon::VolLow
                } else if vol < 66.0 {
                    Icon::VolMid
                } else if vol <= 100.5 {
                    Icon::VolMax
                } else {
                    Icon::VolOver
                }
            },
            17.0,
            move || {
                if !state.muted.get() && state.volume.get() > 100.5 {
                    c_rgb(ACCENT_STANDALONE)
                } else {
                    c_rgb(TEXT_PRIMARY)
                }
            },
        ),
        state.t("Volume"),
        move || state.active_popover.get() == ActivePopover::Volume,
        || {},
    )
    .on_mouse_up(move |e: &MouseEvent| {
        if e.button == Some(MouseButton::Middle) {
            state.toggle_mute();
        }
    });

    let subs_btn = osd_icon_button(
        icon_reactive(
            move || {
                let sid = state.selected_sid.get();
                let off = !state.sub_visible.get() || sid == "no" || sid == "0";
                if off { Icon::SubsOff } else { Icon::Subs }
            },
            17.0,
        ),
        state.t("Subtitles"),
        move || state.active_popover.get() == ActivePopover::Subtitles,
        || {},
    );

    let audio_btn = osd_icon_button(
        icon_reactive(
            move || {
                let aid = state.selected_aid.get();
                let off = aid == "no" || aid == "0";
                if off { Icon::AudioOff } else { Icon::Audio }
            },
            17.0,
        ),
        state.t("Audio"),
        move || state.active_popover.get() == ActivePopover::AudioTracks,
        || {},
    );

    let mut buttons: Vec<AnyElement> = vec![
        osd_icon_button(icon(Icon::Prev, 16.0), state.t("Previous"), false, move || {
            state.playlist_prev();
        })
        .disabled(move || !state.can_go_prev())
        .into_element(),
        osd_icon_button(
            icon_reactive(
                move || {
                    if state.paused.get() || state.eof.get() {
                        Icon::Play
                    } else {
                        Icon::Pause
                    }
                },
                17.0,
            ),
            state.t("Play/Pause"),
            false,
            move || state.toggle_pause(),
        )
        .into_element(),
        osd_icon_button(icon(Icon::Next, 16.0), state.t("Next"), false, move || {
            state.playlist_next();
        })
        .disabled(move || !state.can_go_next())
        .into_element(),
        volume_popover_anchor(state, volume_btn).into_element(),
        tracks_menu_dropdown(state, "sub", ActivePopover::Subtitles, subs_btn).into_element(),
        tracks_menu_dropdown(state, "audio", ActivePopover::AudioTracks, audio_btn).into_element(),
    ];

    if show_video {
        let video_btn = osd_icon_button(
            icon(Icon::Video, 17.0),
            state.t("Video"),
            move || state.active_popover.get() == ActivePopover::VideoTracks,
            || {},
        );
        buttons.push(
            tracks_menu_dropdown(state, "video", ActivePopover::VideoTracks, video_btn)
                .into_element(),
        );
    }
    if show_chapters {
        let ch_btn = osd_icon_button(
            icon(Icon::Chapters, 17.0),
            state.t("Chapters"),
            move || state.active_popover.get() == ActivePopover::Chapters,
            || {},
        );
        buttons.push(chapters_menu_dropdown(state, ch_btn).into_element());
    }
    buttons
}

fn build_right_control_buttons(state: CineState, show_shuffle: bool) -> Vec<AnyElement> {
    let mut buttons: Vec<AnyElement> = Vec::with_capacity(6);
    if show_shuffle {
        buttons.push(
            osd_toggle_button(
                icon(Icon::Shuffle, 16.0),
                state.t("Shuffle Playlist"),
                move || state.shuffle.get(),
                false,
                move || state.toggle_shuffle(),
            )
            .into_element(),
        );
    }
    buttons.push(
        osd_toggle_button(
            icon_reactive_tinted(
                || Icon::AbLoop,
                16.0,
                move || {
                    if state.ab_loop_a.get() && !state.ab_loop_b.get() {
                        c_rgb(ACCENT_STANDALONE)
                    } else {
                        c_rgb(TEXT_PRIMARY)
                    }
                },
            ),
            state.t("Set/Clear A-B Loop Points"),
            move || state.ab_loop_a.get() && state.ab_loop_b.get(),
            move || state.ab_loop_a.get() && !state.ab_loop_b.get(),
            move || state.toggle_ab_loop(),
        )
        .into_element(),
    );
    buttons.push(
        osd_toggle_button(
            icon_reactive(
                move || match state.loop_mode.get() {
                    LoopMode::File => Icon::RepeatFile,
                    LoopMode::Off | LoopMode::Playlist => Icon::Repeat,
                },
                16.0,
            ),
            state.t("Loop"),
            move || state.loop_mode.get() != LoopMode::Off,
            false,
            move || state.cycle_loop(),
        )
        .into_element(),
    );
    buttons.push(
        osd_icon_button(
            icon(Icon::Playlist, 16.0),
            state.t("Playlist"),
            move || state.active_modal.get() == ActiveModal::Playlist,
            move || state.toggle_playlist_modal(),
        )
        .into_element(),
    );
    let options_btn = osd_icon_button(
        icon(Icon::Options, 16.0),
        state.t("Options"),
        move || state.active_popover.get() == ActivePopover::Options,
        || {},
    );
    buttons.push(options_popover_anchor(state, options_btn).into_element());
    buttons.push(
        osd_icon_button(
            icon_reactive(
                move || {
                    if state.fullscreen.get() {
                        Icon::Restore
                    } else {
                        Icon::Fullscreen
                    }
                },
                16.0,
            ),
            state.t("Fullscreen"),
            false,
            move || state.toggle_fullscreen(),
        )
        .into_element(),
    );
    buttons
}

/// Renders white chapter tick marks above and A-B loop marks below the seek trough.
fn seek_marks_overlay(state: CineState) -> AnyElement {
    dynamic(move || {
        let dur = state.duration.get();
        if dur <= 0.0 {
            return view().into_element();
        }
        let chapters = state.chapters.get();
        let ab_a = state.ab_loop_a_time.get();
        let ab_b = state.ab_loop_b_time.get();
        if chapters.is_empty() && ab_a.is_none() && ab_b.is_none() {
            return view().into_element();
        }
        let bar_w = state.seek_bar_width.get().max(1.0);
        let mut layer = view()
            .absolute()
            .inset_0()
            .pointer_events(PointerEvents::None);

        for ch in chapters {
            if ch.time > 0.0 && ch.time < dur {
                let x = ((ch.time / dur) as f32 * bar_w).clamp(2.0, bar_w - 2.0);
                layer = layer.child(
                    view()
                        .absolute()
                        .top(px(4.0))
                        .left(px(x))
                        .w(px(2.0))
                        .h(px(4.0))
                        .rounded_full()
                        .bg(c_rgba(0xFFFFFF, 0.90)),
                );
            }
        }
        for ts in [ab_a, ab_b].into_iter().flatten() {
            if ts >= 0.0 && ts <= dur {
                let x = ((ts / dur) as f32 * bar_w).clamp(2.0, bar_w - 2.0);
                layer = layer.child(
                    view()
                        .absolute()
                        .bottom(px(4.0))
                        .left(px(x))
                        .w(px(2.5))
                        .h(px(5.0))
                        .rounded_full()
                        .bg(c_rgb(ACCENT_STANDALONE)),
                );
            }
        }
        layer.into_element()
    })
}

/// Floating seek-bar hover time/chapter tooltip pill + optional live video thumbnail preview.
///
/// Mounts once per hover session via `when(...)` and updates position, time label, and thumbnail
/// `seekTime` in place so moving the pointer across the seek bar never tears down or recreates
/// the native `cine/thumb` libmpv preview instance.
pub fn seek_hover_tooltip_layer(state: CineState) -> AnyElement {
    when(
        move || {
            state.seek_hover_ratio.get().is_some()
                && !state.idle.get()
                && state.osd_visible.get()
        },
        move || {
            let hover_label = computed(move || {
                let hover_time = state.seek_hover_time.get();
                let time_str = format_time(hover_time);
                match state.chapter_title_at(hover_time).map(|(t, _)| t) {
                    Some(ch) => format!("{time_str} \u{2010} {ch}"),
                    None => time_str,
                }
            });

            view()
                .absolute()
                .inset_0()
                .z_index(30)
                .pointer_events(PointerEvents::None)
                .child(when(
                    move || {
                        state.settings.get().thumbnail_preview
                            && state.is_local_media.get()
                            && !state.is_audio_only.get()
                            && !state.path.get().is_empty()
                    },
                    move || {
                        view()
                            .absolute()
                            .bottom(px(86.0))
                            .left(move || {
                                let ratio = state.seek_hover_ratio.get().unwrap_or(0.0);
                                let bar_w = state.seek_bar_width.get().max(100.0);
                                let win_w = window().width.0.max(332.0);
                                let center_x = 18.0 + (ratio as f32) * bar_w;
                                let (tw, _) = state.thumb_dimensions();
                                px((center_x - tw * 0.5).clamp(8.0, (win_w - tw - 8.0).max(8.0)))
                            })
                            .w(move || px(state.thumb_dimensions().0))
                            .h(move || px(state.thumb_dimensions().1))
                            .rounded_xl()
                            .overflow_hidden()
                            .bg(c_rgb(0x0A0A0C))
                            .border_1()
                            .border_color(c_rgba(0x909090, 0.44))
                            .shadow(drop_shadow(c_rgba(0x141414, 0.55), 8.0, 2.0))
                            .child(
                                native(THUMB_COMPONENT_NAME)
                                    .w_full()
                                    .h_full()
                                    .prop("mediaPath", move || json!(state.path.get()))
                                    .prop("seekTime", move || json!(state.seek_hover_time.get())),
                            )
                    },
                ))
                .child(
                    view()
                        .absolute()
                        .bottom(px(44.0))
                        .left(move || {
                            let ratio = state.seek_hover_ratio.get().unwrap_or(0.0);
                            let bar_w = state.seek_bar_width.get().max(100.0);
                            let win_w = window().width.0.max(332.0);
                            let center_x = 18.0 + (ratio as f32) * bar_w;
                            let approx_pill_w =
                                (hover_label.get().chars().count() as f32 * 8.0 + 24.0)
                                    .clamp(58.0, 280.0);
                            px((center_x - approx_pill_w * 0.5)
                                .clamp(8.0, (win_w - approx_pill_w - 8.0).max(8.0)))
                        })
                        .px(px(10.0))
                        .py(px(6.0))
                        .rounded_xl()
                        .bg(popover_bg())
                        .border_1()
                        .border_color(c_rgba(0xFFFFFF, 0.08))
                        .shadow(drop_shadow(c_rgba(0x000000, 0.36), 6.0, 1.0))
                        .child(
                            text(move || hover_label.get())
                                .text_size(px(13.0))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(c_rgb(TEXT_PRIMARY)),
                        ),
                )
        },
    )
    .into_element()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn narrow_control_bar_wraps_all_buttons_into_multiple_rows() {
        assert_eq!(compute_wrapped_control_row_sizes(12, 354.0), vec![9, 3]);
        assert_eq!(compute_wrapped_control_row_sizes(12, 306.0), vec![8, 4]);
        let rows = compute_wrapped_control_row_sizes(14, 306.0);
        assert_eq!(rows.iter().sum::<usize>(), 14);
        assert_eq!(rows, vec![8, 6]);
    }
}
