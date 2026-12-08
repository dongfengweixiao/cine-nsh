//! Pure-Rust NSH UI root (`CineApp` & `CinePlayer`).

pub mod controls;
pub mod dialogs;
pub mod icons;
pub mod options_panel;
pub mod start_page;
pub mod theme;

use nsh_core::{
    desktop::{TitleBarOptions, TitleBarStyle, WindowAttributes},
    element::desktop::window as desktop_window,
    platform::Idiom,
    prelude::*,
};
use serde_json::json;

use crate::{
    config::{PrimaryClickAction, SecondaryClickAction},
    mpv_component::MPV_COMPONENT_NAME,
    state::{ActiveModal, ActivePopover, CineState, ContextMenuPos},
    ui::{
        controls::{active_popover_layer, osd_controls_bar, osd_header_bar},
        dialogs::active_modal_layer,
        icons::{Icon, icon},
        start_page::start_page,
        theme::{
            ACCENT, BG_CANVAS, TEXT_PRIMARY, c_rgb, c_rgba, menu_action_row, popover_card,
            separator_line,
        },
    },
};

/// Top-level NSH Rust application root.
///
/// On desktops it declares the `"main"` native window; on headless/other surfaces
/// it mounts [`CinePlayer`] directly.
#[component]
pub fn CineApp() -> impl IntoElement {
    if os().is_desktop() && idiom() != Idiom::Terminal {
        let mut title_bar = TitleBarOptions::default();
        title_bar.style = TitleBarStyle::Hidden;
        title_bar.height = Some(px(46.0));

        let mut attrs = WindowAttributes::default();
        attrs.title = Some("Cine".to_owned());
        attrs.title_bar = Some(title_bar);
        attrs.min_size = Some(Some(size(px(332.0), px(187.0))));

        desktop_window()
            .id("main")
            .attributes(attrs)
            .default_size(size(px(960.0), px(600.0)))
            .open(true)
            .content(|| cine_player())
            .into_element()
    } else {
        cine_player().into_element()
    }
}

/// Core player surface mounted inside the main window (also directly testable headlessly).
#[component]
pub fn CinePlayer() -> impl IntoElement {
    let state = CineState::new();
    register_shortcuts(state);

    // Sync window title reactively with current media title.
    effect(move || {
        let title = state.title.get();
        let mut attrs = nsh_core::desktop::WindowAttributes::default();
        attrs.title = Some(title);
        state.win_ref.with(|w| w.set(attrs));
    });

    // Keep fullscreen signal in sync when toggled natively (e.g. via F11 or WM controls).
    effect(move || {
        if let Some(ws) = state.win_ref.with(|w| w.state()) {
            let is_fs = ws.mode == nsh_core::desktop::WindowMode::FullScreen;
            if state.fullscreen.get_untracked() != is_fs {
                state.fullscreen.set(is_fs);
            }
        }
    });

    view()
        .relative()
        .size_full()
        .bg(c_rgb(BG_CANVAS))
        .overflow_hidden()
        .on_mouse_move(move |_: &MouseEvent| {
            if !state.idle.get_untracked() {
                state.bump_osd();
            }
        })
        .on_wheel(move |e: &WheelEvent| {
            if state.idle.get_untracked()
                || state.active_modal.get_untracked() != ActiveModal::None
                || state.active_popover.get_untracked() != ActivePopover::None
            {
                return;
            }
            let delta = e.delta.points(px(20.0));
            let dy = delta.y.0;
            let dx = delta.x.0;
            if e.modifiers.shift {
                if dy.abs() > 0.01 {
                    state.seek_relative(if dy < 0.0 { 5.0 } else { -5.0 });
                }
            } else if e.modifiers.ctrl {
                if dy.abs() > 0.01 {
                    let cur = state.options.get_untracked().zoom;
                    state.set_zoom(cur + if dy < 0.0 { 0.05 } else { -0.05 });
                }
            } else if dx.abs() > dy.abs() && dx.abs() > 0.1 {
                state.seek_relative(if dx > 0.0 { 5.0 } else { -5.0 });
            } else if dy.abs() > 0.01 {
                state.add_volume(if dy < 0.0 { 5.0 } else { -5.0 });
            }
        })
        .on_file_drag_enter(move |_: &FileDragEvent| {
            state.drag_hover.set(true);
        })
        .on_file_drag_leave(move || {
            state.drag_hover.set(false);
        })
        .on_file_drop(move |e: &FileDropEvent| {
            state.drag_hover.set(false);
            let paths: Vec<String> = e.uris.iter().map(|u| u.to_string()).collect();
            let append = state.active_modal.get_untracked() == ActiveModal::Playlist;
            state.load_paths(paths, append);
        })
        // Layer 1: Native libmpv OpenGL video surface
        .child(
            native(MPV_COMPONENT_NAME)
                .element_ref(&state.mpv_ref)
                .absolute()
                .inset_0()
                .prop("graphicsOffload", move || {
                    json!(state.settings.get().graphics_offload)
                })
                .on_native_event(move |ev: &NativeEvent| {
                    state.handle_mpv_event(ev);
                }),
        )
        // Layer 2: Click & context-menu surface over video (dismisses popovers / toggles play / fullscreen)
        .child(
            view()
                .absolute()
                .inset_0()
                .on_press(move |e: &PressEvent| {
                    if state.active_popover.get_untracked() != ActivePopover::None
                        || state.context_menu.get_untracked().is_some()
                    {
                        state.close_popups();
                        return;
                    }
                    if state.idle.get_untracked() {
                        return;
                    }
                    if e.clicks >= 2 {
                        state.toggle_fullscreen();
                        return;
                    }
                    match state.settings.get_untracked().left_click {
                        PrimaryClickAction::PlayPause | PrimaryClickAction::FocusPlayPause => {
                            state.toggle_pause();
                        }
                        PrimaryClickAction::Bypass => {
                            state.bump_osd();
                        }
                    }
                })
                .on_context_menu(move |e: &ContextMenuEvent| {
                    state.active_popover.set(ActivePopover::None);
                    match state.settings.get_untracked().right_click {
                        SecondaryClickAction::PlayPause if !state.idle.get_untracked() => {
                            state.toggle_pause();
                        }
                        SecondaryClickAction::ContextMenu | SecondaryClickAction::PlayPause => {
                            state.context_menu.set(Some(ContextMenuPos {
                                x: e.page_position.x.0,
                                y: e.page_position.y.0,
                            }));
                        }
                        SecondaryClickAction::Bypass => {}
                    }
                }),
        )
        // Layer 3: Audio-only placeholder icon
        .child(when(
            move || !state.idle.get() && state.is_audio_only.get(),
            || {
                view()
                    .absolute()
                    .inset_0()
                    .pointer_events(PointerEvents::None)
                    .flex()
                    .items_center()
                    .justify_center()
                    .opacity(0.35)
                    .child(icon(Icon::AudioGeneric, 128.0))
            },
        ))
        // Layer 4: Start Page (when idle)
        .child(when(
            move || state.idle.get(),
            move || start_page(state),
        ))
        // Layer 5: Loading / Buffering indicator
        .child(when(
            move || state.loading.get() || state.buffering.get(),
            || {
                view()
                    .absolute()
                    .inset_0()
                    .pointer_events(PointerEvents::None)
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(
                        view()
                            .px(px(18.0))
                            .py(px(10.0))
                            .rounded_full()
                            .bg(c_rgba(0x0E1016, 0.85))
                            .border_1()
                            .border_color(c_rgba(0xFFFFFF, 0.14))
                            .child(
                                text("Loading…")
                                    .text_size(px(13.0))
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(c_rgb(TEXT_PRIMARY)),
                            ),
                    )
            },
        ))
        // Layer 6: Transient Center Icon Indicator (play/pause/mute feedback)
        .child(dynamic(move || match state.center_badge.get() {
            None => view().into_element(),
            Some(kind) => {
                let ic = match kind.as_str() {
                    "pause" => Icon::Pause,
                    "mute" => Icon::VolMute,
                    "volume" => Icon::VolMax,
                    _ => Icon::Play,
                };
                view()
                    .absolute()
                    .inset_0()
                    .pointer_events(PointerEvents::None)
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(
                        view()
                            .w(px(76.0))
                            .h(px(76.0))
                            .rounded_full()
                            .bg(c_rgba(0x0E1016, 0.78))
                            .border_1()
                            .border_color(c_rgba(0xFFFFFF, 0.14))
                            .flex()
                            .items_center()
                            .justify_center()
                            .child(icon(ic, 34.0)),
                    )
                    .into_element()
            }
        }))
        // Layer 7: OSD Top Header & Bottom Controls
        .child(when(
            move || state.osd_visible.get() || state.idle.get(),
            move || {
                view()
                    .absolute()
                    .top(px(0.0))
                    .left(px(0.0))
                    .right(px(0.0))
                    .z_index(20)
                    .child(osd_header_bar(state))
            },
        ))
        .child(when(
            move || !state.idle.get() && state.osd_visible.get(),
            move || {
                view()
                    .absolute()
                    .bottom(px(0.0))
                    .left(px(0.0))
                    .right(px(0.0))
                    .z_index(20)
                    .child(osd_controls_bar(state))
            },
        ))
        // Layer 8: Popovers (Open menu, Main menu, Volume, Tracks, Chapters, Video Options)
        .child(active_popover_layer(state))
        // Layer 9: Right-click Context Menu
        .child(dynamic(move || match state.context_menu.get() {
            None => view().into_element(),
            Some(pos) => view()
                .absolute()
                .top(px(pos.y.max(12.0)))
                .left(px(pos.x.max(12.0)))
                .z_index(50)
                .child(context_menu_card(state))
                .into_element(),
        }))
        // Layer 10: Drag & Drop indicator overlay (above modals when Playlist is open)
        .child(when(
            move || state.drag_hover.get(),
            move || {
                view()
                    .absolute()
                    .inset_0()
                    .z_index(85)
                    .pointer_events(PointerEvents::None)
                    .bg(c_rgba(ACCENT, 0.22))
                    .border_2()
                    .border_color(c_rgb(ACCENT))
                    .flex()
                    .flex_col()
                    .items_center()
                    .justify_center()
                    .gap(px(12.0))
                    .child(icon(Icon::ListAdd, 56.0))
                    .child(
                        text(move || {
                            if state.active_modal.get() == ActiveModal::Playlist {
                                state.t("Add to Playlist")
                            } else {
                                state.t("Drop files to play")
                            }
                        })
                        .text_size(px(22.0))
                        .font_weight(FontWeight::BOLD)
                        .text_color(c_rgb(TEXT_PRIMARY)),
                    )
            },
        ))
        // Layer 11: Modal Dialogs
        .child(active_modal_layer(state))
        // Layer 12: Toast banner
        .child(dynamic(move || match state.toast_text.get() {
            None => view().into_element(),
            Some(msg) => view()
                .absolute()
                .top(px(64.0))
                .left(px(0.0))
                .right(px(0.0))
                .z_index(90)
                .pointer_events(PointerEvents::None)
                .flex()
                .items_center()
                .justify_center()
                .child(
                    view()
                        .px(px(16.0))
                        .py(px(8.0))
                        .rounded_full()
                        .bg(c_rgba(0x161922, 0.94))
                        .border_1()
                        .border_color(c_rgba(0xFFFFFF, 0.16))
                        .child(
                            text(msg)
                                .text_size(px(13.0))
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(c_rgb(TEXT_PRIMARY)),
                        ),
                )
                .into_element(),
        }))
}

fn context_menu_card(state: CineState) -> View {
    let mut card = popover_card(224.0);
    if !state.idle.get_untracked() {
        card = card
            .child(menu_action_row(
                state.t("Play/Pause"),
                Some("Space"),
                false,
                move || {
                    state.toggle_pause();
                    state.close_popups();
                },
            ))
            .child(menu_action_row(
                state.t("Previous"),
                None,
                false,
                move || {
                    state.playlist_prev();
                    state.close_popups();
                },
            ))
            .child(menu_action_row(state.t("Next"), None, false, move || {
                state.playlist_next();
                state.close_popups();
            }))
            .child(separator_line());
    }

    card.child(menu_action_row(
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
        state.t("Playlist"),
        Some("Ctrl+P"),
        false,
        move || state.toggle_playlist_modal(),
    ))
    .child(menu_action_row(
        state.t("Watch History"),
        Some("Ctrl+H"),
        false,
        move || state.open_modal(ActiveModal::History),
    ))
    .child(menu_action_row(
        state.t("Preferences"),
        Some("Ctrl+,"),
        false,
        move || state.open_modal(ActiveModal::Preferences),
    ))
}

fn register_shortcuts(state: CineState) {
    // Application shortcuts
    on_key("ctrl+o", move |_| state.prompt_open_files(false));
    on_key("ctrl+shift+o", move |_| state.prompt_open_files(true));
    on_key("ctrl+i", move |_| state.prompt_open_folder(false));
    on_key("ctrl+shift+i", move |_| state.prompt_open_folder(true));
    on_key("ctrl+u", move |_| {
        state.open_modal(ActiveModal::OpenUrl { append: false });
    });
    on_key("ctrl+shift+u", move |_| {
        state.open_modal(ActiveModal::OpenUrl { append: true });
    });
    on_key("ctrl+p", move |_| state.toggle_playlist_modal());
    on_key("ctrl+f", move |_| {
        if state.active_modal.get_untracked() == ActiveModal::Playlist {
            state.toggle_playlist_search();
        }
    });
    on_key("ctrl+h", move |_| state.open_modal(ActiveModal::History));
    on_key("ctrl+,", move |_| state.open_modal(ActiveModal::Preferences));
    on_key("ctrl+/", move |_| state.open_modal(ActiveModal::Shortcuts));
    // Note: Ctrl+Q is natively reserved by NSH to quit the application.

    // Escape: close playlist popovers/search -> close modal -> close popups -> exit fullscreen
    on_key("escape", move |_| {
        if state.active_modal.get_untracked() == ActiveModal::Playlist {
            if state.playlist_row_menu.get_untracked().is_some()
                || state.playlist_add_menu_open.get_untracked()
            {
                state.playlist_row_menu.set(None);
                state.playlist_add_menu_open.set(false);
                return;
            }
            if state.playlist_search_open.get_untracked() {
                state.toggle_playlist_search();
                return;
            }
        }
        if state.active_modal.get_untracked() != ActiveModal::None {
            state.close_modal();
        } else if state.active_popover.get_untracked() != ActivePopover::None
            || state.context_menu.get_untracked().is_some()
        {
            state.close_popups();
        } else {
            state.exit_fullscreen();
        }
    });

    // Playback & transport shortcuts (ignored while a modal dialog is open)
    let when_playing = move |f: fn(CineState)| {
        move |_: &str| {
            if state.active_modal.get_untracked() == ActiveModal::None {
                f(state);
            }
        }
    };

    on_key("space", when_playing(|s| s.toggle_pause()));
    on_key("k", when_playing(|s| s.toggle_pause()));
    on_key("p", when_playing(|s| s.toggle_pause()));
    on_key("left", when_playing(|s| s.seek_relative(-5.0)));
    on_key("right", when_playing(|s| s.seek_relative(5.0)));
    on_key("j", when_playing(|s| s.seek_relative(-10.0)));
    on_key("l", when_playing(|s| s.seek_relative(10.0)));
    on_key("up", when_playing(|s| s.add_volume(5.0)));
    on_key("down", when_playing(|s| s.add_volume(-5.0)));
    on_key("m", when_playing(|s| s.toggle_mute()));
    on_key("f", when_playing(|s| s.toggle_fullscreen()));
    // Note: F11 is natively reserved by NSH to toggle full screen.
    on_key("ctrl+l", when_playing(|s| s.toggle_ab_loop()));
    on_key("shift+l", when_playing(|s| s.cycle_loop()));
    on_key("ctrl+left", when_playing(|s| {
        s.send_mpv("add_chapter", json!({ "delta": -1 }));
    }));
    on_key("ctrl+right", when_playing(|s| {
        s.send_mpv("add_chapter", json!({ "delta": 1 }));
    }));
    on_key("ctrl+[", when_playing(|s| {
        s.send_mpv("frame_step", json!({ "dir": -1 }));
    }));
    on_key("ctrl+]", when_playing(|s| {
        s.send_mpv("frame_step", json!({ "dir": 1 }));
    }));
    on_key("[", when_playing(|s| {
        let next = (s.speed.get_untracked() / 1.1).max(0.25);
        s.set_speed(next);
        s.show_toast(format!("{}: {:.2}x", s.t_now("Speed"), next));
    }));
    on_key("]", when_playing(|s| {
        let next = (s.speed.get_untracked() * 1.1).min(10.0);
        s.set_speed(next);
        s.show_toast(format!("{}: {:.2}x", s.t_now("Speed"), next));
    }));
    on_key("backspace", when_playing(|s| {
        s.set_speed(1.0);
        s.show_toast(format!("{}: 1.00x", s.t_now("Speed")));
    }));
    on_key("c", when_playing(|s| {
        let next = !s.sub_visible.get_untracked();
        s.send_mpv("set_prop", json!({ "name": "sub-visibility", "value": next }));
        s.show_toast(s.t_now(if next { "Subtitles On" } else { "Subtitles Hidden" }));
    }));
    on_key("z", when_playing(|s| {
        s.send_mpv("cycle_track", json!({ "prop": "sub", "dir": "up" }));
    }));
    on_key("shift+z", when_playing(|s| {
        s.send_mpv("cycle_track", json!({ "prop": "sub", "dir": "down" }));
    }));
    on_key("a", when_playing(|s| {
        s.send_mpv("cycle_track", json!({ "prop": "audio", "dir": "up" }));
    }));
    on_key("shift+a", when_playing(|s| {
        s.send_mpv("cycle_track", json!({ "prop": "audio", "dir": "down" }));
    }));
    on_key(",", when_playing(|s| {
        let next = s.options.get_untracked().sub_delay - 0.1;
        s.set_sub_delay(next);
        s.show_toast(format!("{}: {:.1}s", s.t_now("Subtitle Delay"), next));
    }));
    on_key(".", when_playing(|s| {
        let next = s.options.get_untracked().sub_delay + 0.1;
        s.set_sub_delay(next);
        s.show_toast(format!("{}: {:.1}s", s.t_now("Subtitle Delay"), next));
    }));
    on_key("=", when_playing(|s| {
        let next = s.options.get_untracked().zoom + 0.05;
        s.set_zoom(next);
        s.show_toast(format!("{}: {:.2}", s.t_now("Zoom"), next));
    }));
    on_key("-", when_playing(|s| {
        let next = s.options.get_untracked().zoom - 0.05;
        s.set_zoom(next);
        s.show_toast(format!("{}: {:.2}", s.t_now("Zoom"), next));
    }));
    on_key("s", when_playing(|s| {
        s.send_mpv("screenshot", json!({ "mode": "subtitles" }));
    }));
    on_key("shift+s", when_playing(|s| {
        s.send_mpv("screenshot", json!({ "mode": "video" }));
    }));
    on_key("1", when_playing(|s| {
        let next = s.options.get_untracked().contrast - 1;
        s.set_eq("contrast", next);
        s.show_toast(format!("{}: {next}", s.t_now("Contrast")));
    }));
    on_key("2", when_playing(|s| {
        let next = s.options.get_untracked().contrast + 1;
        s.set_eq("contrast", next);
        s.show_toast(format!("{}: {next}", s.t_now("Contrast")));
    }));
    on_key("3", when_playing(|s| {
        let next = s.options.get_untracked().brightness - 1;
        s.set_eq("brightness", next);
        s.show_toast(format!("{}: {next}", s.t_now("Brightness")));
    }));
    on_key("4", when_playing(|s| {
        let next = s.options.get_untracked().brightness + 1;
        s.set_eq("brightness", next);
        s.show_toast(format!("{}: {next}", s.t_now("Brightness")));
    }));
    on_key("5", when_playing(|s| {
        let next = s.options.get_untracked().gamma - 1;
        s.set_eq("gamma", next);
        s.show_toast(format!("{}: {next}", s.t_now("Gamma")));
    }));
    on_key("6", when_playing(|s| {
        let next = s.options.get_untracked().gamma + 1;
        s.set_eq("gamma", next);
        s.show_toast(format!("{}: {next}", s.t_now("Gamma")));
    }));
    on_key("7", when_playing(|s| {
        let next = s.options.get_untracked().saturation - 1;
        s.set_eq("saturation", next);
        s.show_toast(format!("{}: {next}", s.t_now("Saturation")));
    }));
    on_key("8", when_playing(|s| {
        let next = s.options.get_untracked().saturation + 1;
        s.set_eq("saturation", next);
        s.show_toast(format!("{}: {next}", s.t_now("Saturation")));
    }));
}
