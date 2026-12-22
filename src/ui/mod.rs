//! Pure-Rust NSH UI root (`CineApp` & `CinePlayer`).

pub mod components;
pub mod controls;
pub mod dialogs;
pub mod icons;
pub mod options_panel;
pub mod start_page;
pub mod theme;

use nsh_core::{
    desktop::{MenuRole, TitleBarOptions, TitleBarStyle, WindowAttributes},
    element::desktop::{MenuItem, set_application_menu, window as desktop_window},
    platform::{Idiom, Os},
    prelude::*,
};
use nsh_longbridge::{
    context_menu, dropdown_menu_item, dropdown_menu_separator, dropdown_menu_shortcut,
};
use serde_json::json;

use crate::{
    config::{APP_NAME, PrimaryClickAction, SecondaryClickAction},
    mpv_component::MPV_COMPONENT_NAME,
    state::{ActiveModal, ActivePopover, CineState},
    ui::{
        controls::{osd_controls_bar, osd_header_bar, seek_hover_tooltip_layer},
        dialogs::active_modal_layer,
        icons::{Icon, icon},
        start_page::start_page,
        theme::{
            ACCENT, BG_CANVAS, MOTION_FAST, TEXT_PRIMARY, apply_cine_theme_scope, c_rgb, c_rgba,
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
        attrs.title = Some(APP_NAME.to_owned());
        attrs.title_bar = Some(title_bar);
        attrs.min_size = Some(Some(size(px(332.0), px(187.0))));

        desktop_window()
            .id("main")
            .attributes(attrs)
            .default_size(size(px(960.0), px(600.0)))
            .open(true)
            .content(cine_player)
            .into_element()
    } else {
        cine_player().into_element()
    }
}

/// Core player surface mounted inside the main window (also directly testable headlessly).
#[component]
pub fn CinePlayer() -> impl IntoElement {
    apply_cine_theme_scope();
    let state = CineState::new();
    register_shortcuts(state);

    // Register native desktop application menu (macOS menu bar + desktop accelerators),
    // reactively updated when locale or playback availability changes.
    effect(move || {
        install_application_menu(state);
    });

    // Sync window title reactively with current media title.
    effect(move || {
        let title = state.title.get();
        let mut attrs = nsh_core::desktop::WindowAttributes::default();
        attrs.title = Some(title);
        state.win_ref.with(|w| w.set(attrs));
    });

    // Sync native GTK window controls (minimize/maximize/close) & overlay Main Menu button
    // with OSD visibility, fullscreen, modal/popover state, and active locale.
    effect(move || {
        let visible = state.osd_visible.get() || state.idle.get();
        let fs = state.fullscreen.get();
        let menu_open = state.active_popover.get() == ActivePopover::MainMenu;
        let menu_dimmed =
            state.active_modal.get() != ActiveModal::None || state.drag_hover.get();
        let menu_tooltip = state.t("Main Menu");
        state.send_mpv(
            "set_chrome_visible",
            json!({
                "visible": visible,
                "fullscreen": fs,
                "menu_open": menu_open,
                "menu_dimmed": menu_dimmed,
                "menu_tooltip": menu_tooltip,
            }),
        );
    });

    // Keep fullscreen & focus state in sync with native window changes.
    effect(move || {
        if let Some(ws) = state.win_ref.with(|w| w.state()) {
            let is_fs = ws.mode == nsh_core::desktop::WindowMode::FullScreen;
            if state.fullscreen.get_untracked() != is_fs {
                state.fullscreen.set(is_fs);
                state.osd_hovered.set(false);
                state.last_mouse_pos.set(None);
                if !state.idle.get_untracked() {
                    state.bump_osd();
                }
            }
            if !ws.focused {
                state.window_inactive.set(true);
                state.end_speed_hold();
            } else if state.window_inactive.get_untracked() {
                let s = state;
                drop(set_timeout(std::time::Duration::from_millis(200), move || {
                    s.window_inactive.set(false);
                }));
            }
        }
    });

    // Smooth touchpad scroll accumulator so trackpads do not spam discrete steps.
    let wheel_acc_x = signal(0.0_f32);
    let wheel_acc_y = signal(0.0_f32);

    view()
        .relative()
        .size_full()
        .bg(c_rgb(BG_CANVAS))
        .overflow_hidden()
        .on_mouse_move(move |e: &MouseEvent| {
            state.on_pointer_moved(e.page_position.x.0, e.page_position.y.0, window().height.0);
        })
        .on_wheel(move |e: &WheelEvent| {
            if state.idle.get_untracked()
                || state.active_modal.get_untracked() != ActiveModal::None
                || state.active_popover.get_untracked() != ActivePopover::None
            {
                return;
            }
            let (step_x, step_y) = if e.delta.precise() {
                let p = e.delta.points(px(20.0));
                let nx = wheel_acc_x.get_untracked() + p.x.0;
                let ny = wheel_acc_y.get_untracked() + p.y.0;
                let sx = if nx.abs() >= 24.0 {
                    wheel_acc_x.set(0.0);
                    nx.signum()
                } else {
                    wheel_acc_x.set(nx);
                    0.0
                };
                let sy = if ny.abs() >= 24.0 {
                    wheel_acc_y.set(0.0);
                    ny.signum()
                } else {
                    wheel_acc_y.set(ny);
                    0.0
                };
                (sx, sy)
            } else {
                let (lx, ly) = e.delta.xy();
                (
                    if lx.abs() > 0.01 { lx.signum() } else { 0.0 },
                    if ly.abs() > 0.01 { ly.signum() } else { 0.0 },
                )
            };

            if e.modifiers.shift {
                if step_y != 0.0 {
                    let delta = if step_y < 0.0 { 5.0 } else { -5.0 };
                    state.send_mpv("seek", json!({ "seconds": delta, "mode": "relative+keyframes" }));
                    state.send_mpv("show_text", json!({ "text": if delta > 0.0 { "+5s" } else { "-5s" } }));
                    state.bump_osd();
                }
            } else if e.modifiers.ctrl {
                if step_y != 0.0 {
                    let cur = state.options.get_untracked().zoom;
                    let next = cur + if step_y < 0.0 { 0.05 } else { -0.05 };
                    state.set_zoom(next);
                    state.send_mpv(
                        "show_text",
                        json!({ "text": format!("{}: {:.2}", state.t_now("Zoom"), state.options.get_untracked().zoom) }),
                    );
                }
            } else if step_x != 0.0 {
                let delta = if step_x > 0.0 { 5.0 } else { -5.0 };
                state.send_mpv("seek", json!({ "seconds": delta, "mode": "relative+keyframes" }));
                state.send_mpv("show_text", json!({ "text": if delta > 0.0 { "+5s" } else { "-5s" } }));
                state.bump_osd();
            } else if step_y != 0.0 {
                state.add_volume(if step_y < 0.0 { 5.0 } else { -5.0 });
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
        // Layer 2: Click, double-click fullscreen, long-press 2x speed & `nsh-longbridge::ContextMenu`
        // over video. Intentionally NOT `window_drag(true)`, because NSH's native drag handler
        // intercepts double-clicks to maximize the window and secondary clicks for WM menus.
        .child(video_context_menu(
            state,
            view()
                .test_id("cine-video-surface")
                .w(move || window().width)
                .h(move || window().height)
                .on_mouse_enter(move |_: &MouseEvent| {
                    state.osd_hovered.set(false);
                })
                .on_press_down(move |e: &PressEvent| {
                    if e.clicks >= 2 {
                        state.cancel_delayed_click_pause();
                        return;
                    }
                    if e.clicks == 1
                        && !state.idle.get_untracked()
                        && state.active_popover.get_untracked() == ActivePopover::None
                    {
                        state.begin_speed_hold();
                    }
                })
                .on_mouse_up(move |e: &MouseEvent| {
                    if state.end_speed_hold() {
                        return;
                    }
                    if state.idle.get_untracked() {
                        return;
                    }
                    match e.button {
                        Some(MouseButton::Middle) => state.toggle_fullscreen(),
                        Some(MouseButton::Back) => state.playlist_prev(),
                        Some(MouseButton::Forward) => state.playlist_next(),
                        _ => {}
                    }
                })
                .on_press(move |e: &PressEvent| {
                    if state.end_speed_hold() {
                        return;
                    }
                    if state.active_popover.get_untracked() != ActivePopover::None {
                        state.close_popups();
                        return;
                    }
                    if state.idle.get_untracked() {
                        return;
                    }
                    if e.clicks >= 2 {
                        state.cancel_delayed_click_pause();
                        if e.clicks == 2 {
                            state.toggle_fullscreen();
                        }
                        return;
                    }
                    match state.settings.get_untracked().left_click {
                        PrimaryClickAction::PlayPause => {
                            state.schedule_delayed_click_pause();
                        }
                        PrimaryClickAction::FocusPlayPause => {
                            if !state.window_inactive.get_untracked() {
                                state.schedule_delayed_click_pause();
                            }
                        }
                        PrimaryClickAction::Bypass => {
                            state.bump_osd();
                        }
                    }
                })
                .on_context_menu(move |_: &ContextMenuEvent| {
                    state.active_popover.set(ActivePopover::None);
                    if state.idle.get_untracked() {
                        return;
                    }
                    if state.settings.get_untracked().right_click == SecondaryClickAction::PlayPause
                    {
                        state.toggle_pause();
                    }
                }),
        ))
        // Layer 3: Audio-only placeholder icon (`window.blp:29-34`: 128px, opacity 0.33)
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
                    .opacity(0.33)
                    .child(icon(Icon::AudioGeneric, 128.0))
            },
        ))
        // Layer 4: Start Page (when idle)
        .child(when(
            move || state.idle.get(),
            move || start_page(state),
        ))
        // Layer 5: Loading / Buffering spinner (`window.blp:53-63`: 90x90 circular rgba(0,0,0,0.5))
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
                            .w(px(90.0))
                            .h(px(90.0))
                            .rounded_full()
                            .bg(c_rgba(0x000000, 0.50))
                            .flex()
                            .items_center()
                            .justify_center()
                            .child(
                                nsh_longbridge::spinner()
                                    .app_class(Some("size-9 text-foreground".into())),
                            ),
                    )
            },
        ))
        // Layer 6: Transient Center Icon Indicator (`window.blp:37-50`: borderless 64px white icon)
        .child(dynamic(move || match state.center_badge.get() {
            None => view().into_element(),
            Some(kind) => {
                let ic = match kind.as_str() {
                    "pause" => Icon::Pause,
                    "mute" => Icon::VolMute,
                    "vol_low" => Icon::VolLow,
                    "vol_mid" => Icon::VolMid,
                    "vol_over" => Icon::VolOver,
                    "volume" => Icon::VolMax,
                    "subs" => Icon::Subs,
                    "subs_off" => Icon::SubsOff,
                    _ => Icon::Play,
                };
                view()
                    .absolute()
                    .inset_0()
                    .pointer_events(PointerEvents::None)
                    .flex()
                    .items_center()
                    .justify_center()
                    .opacity(0.92)
                    .child(icon(ic, 64.0))
                    .into_element()
            }
        }))
        // Layer 7: OSD Top Header, Bottom Controls & Seek-Bar Hover Preview.
        // Kept mounted while active and faded smoothly on the UI thread instead of tearing down
        // and recreating the entire OSD subtree on every 2-second auto-hide cycle.
        .child(
            view()
                .absolute()
                .top(px(0.0))
                .left(px(0.0))
                .right(px(0.0))
                .z_index(20)
                .transition_opacity()
                .duration(move || if reduce_motion() { 0.0 } else { MOTION_FAST })
                .ease_out()
                .opacity(move || {
                    if state.osd_visible.get() || state.idle.get() {
                        1.0_f32
                    } else {
                        0.0_f32
                    }
                })
                .pointer_events(move || {
                    if state.osd_visible.get() || state.idle.get() {
                        PointerEvents::Auto
                    } else {
                        PointerEvents::None
                    }
                })
                .child(osd_header_bar(state)),
        )
        .child(when(
            move || !state.idle.get(),
            move || {
                view()
                    .absolute()
                    .bottom(px(0.0))
                    .left(px(0.0))
                    .right(px(0.0))
                    .z_index(20)
                    .transition_opacity()
                    .duration(move || if reduce_motion() { 0.0 } else { MOTION_FAST })
                    .ease_out()
                    .opacity(move || {
                        if state.osd_visible.get() {
                            1.0_f32
                        } else {
                            0.0_f32
                        }
                    })
                    .pointer_events(move || {
                        if state.osd_visible.get() {
                            PointerEvents::Auto
                        } else {
                            PointerEvents::None
                        }
                    })
                    .child(osd_controls_bar(state))
            },
        ))
        .child(seek_hover_tooltip_layer(state))
        // Layer 10: Drag & Drop indicator overlay (`window.blp:515-545`, `style.css:275-288`)
        .child(when(
            move || state.drag_hover.get(),
            move || {
                let is_playlist = state.active_modal.get() == ActiveModal::Playlist;
                let is_idle = state.idle.get();
                let drop_icon = if is_playlist {
                    Icon::ListAdd
                } else if is_idle {
                    Icon::Play
                } else {
                    Icon::PlayOrSub
                };
                let drop_label = if is_playlist {
                    state.t("Add to Playlist")
                } else if is_idle {
                    state.t("Play")
                } else {
                    state.t("Play or Add Subtitles")
                };
                view()
                    .absolute()
                    .inset_0()
                    .p(px(12.0))
                    .z_index(85)
                    .pointer_events(PointerEvents::None)
                    .bg(c_rgba(0x000000, 0.45))
                    .child(
                        view()
                            .size_full()
                            .rounded(px(7.0))
                            .bg(c_rgba(ACCENT, 0.22))
                            .border_2()
                            .border_color(c_rgb(ACCENT))
                            .flex()
                            .flex_col()
                            .items_center()
                            .justify_center()
                            .gap(px(14.0))
                            .child(icon(drop_icon, 64.0))
                            .child(
                                text(drop_label)
                                    .text_size(px(22.0))
                                    .font_weight(FontWeight::BOLD)
                                    .text_color(c_rgb(TEXT_PRIMARY)),
                            ),
                    )
            },
        ))
        // Layer 11: Modal Dialogs
        .child(active_modal_layer(state))
        // Layer 12: Global `nsh-longbridge` Toaster (BottomCenter via `CINE_TOKENS`)
        .child(nsh_longbridge::toaster())
}

fn video_context_menu(state: CineState, trigger_el: View) -> impl IntoElement {
    context_menu()
        .disabled(move || {
            state.idle.get()
                || state.settings.get().right_click != SecondaryClickAction::ContextMenu
        })
        .content_class(Some(SharedString::from("w-56")))
        .trigger(trigger_el)
        .child(
            dropdown_menu_item()
                .on_select(move || state.toggle_pause())
                .child(state.t("Play/Pause"))
                .child(dropdown_menu_shortcut().child("Space")),
        )
        .child(
            dropdown_menu_item()
                .disabled(move || !state.can_go_prev())
                .on_select(move || state.playlist_prev())
                .child(state.t("Previous")),
        )
        .child(
            dropdown_menu_item()
                .disabled(move || !state.can_go_next())
                .on_select(move || state.playlist_next())
                .child(state.t("Next")),
        )
        .child(dropdown_menu_separator())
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
                .on_select(move || state.open_modal(ActiveModal::Preferences))
                .child(state.t("Preferences"))
                .child(dropdown_menu_shortcut().child("Ctrl+,")),
        )
        .child(
            dropdown_menu_item()
                .on_select(move || state.open_modal(ActiveModal::History))
                .child(state.t("Watch History"))
                .child(dropdown_menu_shortcut().child("Ctrl+H")),
        )
        .child(
            dropdown_menu_item()
                .on_select(move || state.toggle_playlist_modal())
                .child(state.t("Playlist"))
                .child(dropdown_menu_shortcut().child("Ctrl+P")),
        )
}

fn install_application_menu(state: CineState) {
    let is_idle = state.idle.get();
    let can_prev = state.can_go_prev();
    let can_next = state.can_go_next();
    let is_mac = os() == Os::MacOs;

    let mut app_items = vec![
        MenuItem::new(state.t("About Cine NSH"))
            .on_select(move || state.open_modal(ActiveModal::About)),
        MenuItem::separator(),
        MenuItem::new(state.t("Preferences"))
            .shortcut("mod+,")
            .on_select(move || state.open_modal(ActiveModal::Preferences)),
        MenuItem::separator(),
        MenuItem::role(MenuRole::Hide),
    ];
    if is_mac {
        app_items.push(MenuItem::role(MenuRole::HideOthers));
        app_items.push(MenuItem::role(MenuRole::ShowAll));
    }
    app_items.push(MenuItem::separator());
    app_items.push(MenuItem::role(MenuRole::Quit));

    let file_menu = MenuItem::submenu(
        state.t("File"),
        vec![
            MenuItem::new(state.t("New Window"))
                .shortcut("mod+n")
                .on_select(move || state.spawn_new_window()),
            MenuItem::separator(),
            MenuItem::new(state.t("Open Files"))
                .shortcut("mod+o")
                .on_select(move || state.prompt_open_files(false)),
            MenuItem::new(state.t("Open Folder"))
                .shortcut("mod+i")
                .on_select(move || state.prompt_open_folder(false)),
            MenuItem::new(state.t("Open URL"))
                .shortcut("mod+u")
                .on_select(move || state.open_modal(ActiveModal::OpenUrl { append: false })),
            MenuItem::separator(),
            MenuItem::new(state.t("Watch History"))
                .shortcut("mod+h")
                .on_select(move || state.open_modal(ActiveModal::History)),
            MenuItem::separator(),
            MenuItem::role(MenuRole::Close),
        ],
    );

    let playback_menu = MenuItem::submenu(
        state.t("Playback"),
        vec![
            MenuItem::new(state.t("Play/Pause"))
                .disabled(is_idle)
                .on_select(move || state.toggle_pause()),
            MenuItem::new(state.t("Previous"))
                .disabled(!can_prev)
                .on_select(move || state.playlist_prev()),
            MenuItem::new(state.t("Next"))
                .disabled(!can_next)
                .on_select(move || state.playlist_next()),
            MenuItem::separator(),
            MenuItem::new(state.t("Playlist"))
                .shortcut("mod+p")
                .on_select(move || state.toggle_playlist_modal()),
            MenuItem::separator(),
            MenuItem::role(MenuRole::ToggleFullScreen),
        ],
    );

    let window_menu = MenuItem::submenu(
        state.t("Window"),
        vec![
            MenuItem::role(MenuRole::Minimize),
            MenuItem::role(MenuRole::Zoom),
            MenuItem::separator(),
            MenuItem::new(state.t("Keyboard Shortcuts"))
                .shortcut("mod+shift+/")
                .on_select(move || state.open_modal(ActiveModal::Shortcuts)),
        ],
    );

    set_application_menu(Some(vec![
        MenuItem::submenu(APP_NAME, app_items),
        file_menu,
        playback_menu,
        window_menu,
    ]));
}

fn register_shortcuts(state: CineState) {
    // Application & Window shortcuts
    on_key("ctrl+n", move |_| state.spawn_new_window());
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
    on_key("ctrl+s", move |_| {
        if !state.idle.get_untracked() {
            state.toggle_popover(ActivePopover::Subtitles);
        }
    });
    on_key("ctrl+a", move |_| {
        if !state.idle.get_untracked() {
            state.toggle_popover(ActivePopover::AudioTracks);
        }
    });
    on_key("ctrl+c", move |_| {
        if !state.idle.get_untracked() && state.has_chapters_or_editions() {
            state.toggle_popover(ActivePopover::Chapters);
        }
    });
    on_key("ctrl+h", move |_| state.open_modal(ActiveModal::History));
    on_key("ctrl+,", move |_| state.open_modal(ActiveModal::Preferences));
    on_key("ctrl+/", move |_| state.open_modal(ActiveModal::Shortcuts));
    on_key("ctrl+shift+/", move |_| state.open_modal(ActiveModal::Shortcuts));
    on_key("ctrl+shift+s", move |_| {
        if !state.idle.get_untracked() {
            state.save_session(false);
        }
    });
    on_key("shift+q", move |_| {
        if state.active_modal.get_untracked() == ActiveModal::None {
            state.save_session_and_close();
        }
    });
    on_key("ctrl+w", move |_| state.quit_window());
    // Note: Ctrl+Q is natively reserved by NSH to quit the application.

    // Escape: close playlist popovers/search -> close confirm -> close modal -> close popups -> exit fullscreen
    on_key("escape", move |_| {
        if state.active_modal.get_untracked() == ActiveModal::History
            && state.history_clear_confirm.get_untracked()
        {
            state.history_clear_confirm.set(false);
            return;
        }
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
        } else if state.active_popover.get_untracked() != ActivePopover::None {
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

    on_key("q", when_playing(|s| s.quit_window()));
    on_key("tab", when_playing(|s| s.bump_osd()));
    on_key("space", when_playing(|s| s.toggle_pause()));
    on_key("k", when_playing(|s| s.toggle_pause()));
    on_key("p", when_playing(|s| s.toggle_pause()));
    on_key("left", when_playing(|s| {
        s.seek_relative(-5.0);
        s.send_mpv("show_text", json!({ "text": "-5s" }));
    }));
    on_key("right", when_playing(|s| {
        s.seek_relative(5.0);
        s.send_mpv("show_text", json!({ "text": "+5s" }));
    }));
    on_key("j", when_playing(|s| {
        s.seek_relative(-10.0);
        s.send_mpv("show_text", json!({ "text": "-10s" }));
    }));
    on_key("l", when_playing(|s| {
        s.seek_relative(10.0);
        s.send_mpv("show_text", json!({ "text": "+10s" }));
    }));
    on_key("up", when_playing(|s| s.add_volume(5.0)));
    on_key("down", when_playing(|s| s.add_volume(-5.0)));
    on_key("m", when_playing(|s| s.toggle_mute()));
    on_key("f", when_playing(|s| s.toggle_fullscreen()));
    // Note: F11 is natively reserved by NSH to toggle full screen.
    on_key("ctrl+l", when_playing(|s| s.toggle_ab_loop()));
    // Match `shortcuts.py:81`: Shift+L toggles loop-file between "inf" and "no".
    on_key("shift+l", when_playing(|s| {
        let next_on = !s.loop_file_on.get_untracked();
        let mode = if next_on { "file" } else { "off" };
        s.loop_file_on.set(next_on);
        s.loop_playlist_on.set(false);
        s.loop_mode.set(if next_on {
            crate::config::LoopMode::File
        } else {
            crate::config::LoopMode::Off
        });
        s.send_mpv("set_loop", json!({ "mode": mode }));
        s.send_mpv(
            "show_text",
            json!({ "text": format!("{}: {}", s.t_now("Loop"), if next_on { "inf" } else { "no" }) }),
        );
    }));
    on_key("shift+,", when_playing(|s| s.playlist_prev()));
    on_key("shift+.", when_playing(|s| s.playlist_next()));
    on_key("ctrl+left", when_playing(|s| {
        s.send_mpv("add_chapter", json!({ "delta": -1 }));
    }));
    on_key("ctrl+right", when_playing(|s| {
        s.send_mpv("add_chapter", json!({ "delta": 1 }));
    }));
    on_key("ctrl+[", when_playing(|s| {
        s.send_mpv("frame_step", json!({ "dir": -1 }));
        s.send_mpv("show_text", json!({ "text": "-1f" }));
    }));
    on_key("ctrl+]", when_playing(|s| {
        s.send_mpv("frame_step", json!({ "dir": 1 }));
        s.send_mpv("show_text", json!({ "text": "+1f" }));
    }));
    on_key("[", when_playing(|s| {
        let next = (s.speed.get_untracked() / 1.1).max(0.25);
        s.set_speed(next);
        s.send_mpv(
            "show_text",
            json!({ "text": format!("{}: {:.2}x", s.t_now("Speed"), next) }),
        );
    }));
    on_key("]", when_playing(|s| {
        let next = (s.speed.get_untracked() * 1.1).min(10.0);
        s.set_speed(next);
        s.send_mpv(
            "show_text",
            json!({ "text": format!("{}: {:.2}x", s.t_now("Speed"), next) }),
        );
    }));
    on_key("backspace", when_playing(|s| {
        s.set_speed(1.0);
        s.send_mpv(
            "show_text",
            json!({ "text": format!("{}: 1.00x", s.t_now("Speed")) }),
        );
    }));
    on_key("c", when_playing(|s| {
        let next = !s.sub_visible.get_untracked();
        s.send_mpv("set_prop", json!({ "name": "sub-visibility", "value": next }));
        s.flash_center_badge(if next { "subs" } else { "subs_off" });
    }));
    on_key("z", when_playing(|s| {
        s.send_mpv("cycle_track", json!({ "prop": "sub", "dir": "up" }));
    }));
    on_key("shift+z", when_playing(|s| {
        s.send_mpv("cycle_track", json!({ "prop": "sub", "dir": "down" }));
    }));
    on_key("alt+z", when_playing(|s| {
        s.send_mpv("cycle_track", json!({ "prop": "secondary-sid", "dir": "up" }));
    }));
    on_key("ctrl+z", when_playing(|s| {
        s.send_mpv("cycle_track", json!({ "prop": "secondary-sid", "dir": "down" }));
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
        s.send_mpv(
            "show_text",
            json!({ "text": format!("{}: {:.1}", s.t_now("Subtitle Delay"), s.options.get_untracked().sub_delay) }),
        );
    }));
    on_key(".", when_playing(|s| {
        let next = s.options.get_untracked().sub_delay + 0.1;
        s.set_sub_delay(next);
        s.send_mpv(
            "show_text",
            json!({ "text": format!("{}: {:.1}", s.t_now("Subtitle Delay"), s.options.get_untracked().sub_delay) }),
        );
    }));
    on_key("ctrl+-", when_playing(|s| {
        let next = s.options.get_untracked().audio_delay - 0.1;
        s.set_audio_delay(next);
        s.send_mpv(
            "show_text",
            json!({ "text": format!("{}: {:.1}", s.t_now("Audio Delay"), s.options.get_untracked().audio_delay) }),
        );
    }));
    on_key("ctrl+=", when_playing(|s| {
        let next = s.options.get_untracked().audio_delay + 0.1;
        s.set_audio_delay(next);
        s.send_mpv(
            "show_text",
            json!({ "text": format!("{}: {:.1}", s.t_now("Audio Delay"), s.options.get_untracked().audio_delay) }),
        );
    }));
    on_key("ctrl+shift+=", when_playing(|s| {
        let next = s.options.get_untracked().audio_delay + 0.1;
        s.set_audio_delay(next);
        s.send_mpv(
            "show_text",
            json!({ "text": format!("{}: {:.1}", s.t_now("Audio Delay"), s.options.get_untracked().audio_delay) }),
        );
    }));
    on_key("pageup", when_playing(|s| {
        s.send_mpv("mpv_cmd", json!(["add", "sub-pos", "-1"]));
    }));
    on_key("pagedown", when_playing(|s| {
        s.send_mpv("mpv_cmd", json!(["add", "sub-pos", "1"]));
    }));
    on_key("shift+g", when_playing(|s| {
        s.update_settings(|st| {
            st.subtitle_scale = ((st.subtitle_scale + 0.05).min(3.0) * 100.0).round() / 100.0;
        });
        let val = s.settings.get_untracked().subtitle_scale;
        s.send_mpv(
            "show_text",
            json!({ "text": format!("{}: {:.2}", s.t_now("Subtitle Scale"), val) }),
        );
    }));
    on_key("shift+f", when_playing(|s| {
        s.update_settings(|st| {
            st.subtitle_scale = ((st.subtitle_scale - 0.05).max(0.1) * 100.0).round() / 100.0;
        });
        let val = s.settings.get_untracked().subtitle_scale;
        s.send_mpv(
            "show_text",
            json!({ "text": format!("{}: {:.2}", s.t_now("Subtitle Scale"), val) }),
        );
    }));
    on_key("=", when_playing(|s| {
        let next = s.options.get_untracked().zoom + 0.05;
        s.set_zoom(next);
        s.send_mpv(
            "show_text",
            json!({ "text": format!("{}: {:.2}", s.t_now("Zoom"), s.options.get_untracked().zoom) }),
        );
    }));
    on_key("shift+=", when_playing(|s| {
        let next = s.options.get_untracked().zoom + 0.05;
        s.set_zoom(next);
        s.send_mpv(
            "show_text",
            json!({ "text": format!("{}: {:.2}", s.t_now("Zoom"), s.options.get_untracked().zoom) }),
        );
    }));
    on_key("-", when_playing(|s| {
        let next = s.options.get_untracked().zoom - 0.05;
        s.set_zoom(next);
        s.send_mpv(
            "show_text",
            json!({ "text": format!("{}: {:.2}", s.t_now("Zoom"), s.options.get_untracked().zoom) }),
        );
    }));
    on_key("s", when_playing(|s| {
        s.send_mpv("screenshot", json!({ "mode": "subtitles" }));
    }));
    on_key("shift+s", when_playing(|s| {
        s.send_mpv("screenshot", json!({ "mode": "video" }));
    }));
    on_key("i", when_playing(|s| {
        s.send_mpv("mpv_cmd", json!(["script-binding", "stats/display-stats"]));
    }));
    on_key("shift+i", when_playing(|s| {
        s.send_mpv(
            "mpv_cmd",
            json!(["script-binding", "stats/display-stats-toggle"]),
        );
    }));
    on_key("1", when_playing(|s| {
        let next = s.options.get_untracked().contrast - 1;
        s.set_eq("contrast", next);
        s.send_mpv("show_text", json!({ "text": format!("{}: {next}", s.t_now("Contrast")) }));
    }));
    on_key("2", when_playing(|s| {
        let next = s.options.get_untracked().contrast + 1;
        s.set_eq("contrast", next);
        s.send_mpv("show_text", json!({ "text": format!("{}: {next}", s.t_now("Contrast")) }));
    }));
    on_key("3", when_playing(|s| {
        let next = s.options.get_untracked().brightness - 1;
        s.set_eq("brightness", next);
        s.send_mpv("show_text", json!({ "text": format!("{}: {next}", s.t_now("Brightness")) }));
    }));
    on_key("4", when_playing(|s| {
        let next = s.options.get_untracked().brightness + 1;
        s.set_eq("brightness", next);
        s.send_mpv("show_text", json!({ "text": format!("{}: {next}", s.t_now("Brightness")) }));
    }));
    on_key("5", when_playing(|s| {
        let next = s.options.get_untracked().gamma - 1;
        s.set_eq("gamma", next);
        s.send_mpv("show_text", json!({ "text": format!("{}: {next}", s.t_now("Gamma")) }));
    }));
    on_key("6", when_playing(|s| {
        let next = s.options.get_untracked().gamma + 1;
        s.set_eq("gamma", next);
        s.send_mpv("show_text", json!({ "text": format!("{}: {next}", s.t_now("Gamma")) }));
    }));
    on_key("7", when_playing(|s| {
        let next = s.options.get_untracked().saturation - 1;
        s.set_eq("saturation", next);
        s.send_mpv("show_text", json!({ "text": format!("{}: {next}", s.t_now("Saturation")) }));
    }));
    on_key("8", when_playing(|s| {
        let next = s.options.get_untracked().saturation + 1;
        s.set_eq("saturation", next);
        s.send_mpv("show_text", json!({ "text": format!("{}: {next}", s.t_now("Saturation")) }));
    }));
}
