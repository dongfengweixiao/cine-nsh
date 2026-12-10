//! Top client-side OSD header bar.

use nsh_core::{element::desktop::current_window, prelude::*};

use crate::{
    state::{ActivePopover, CineState},
    ui::{
        components::osd_icon_button,
        icons::{Icon, icon},
        theme::{c_rgb, c_rgba},
    },
};

/// Custom client-side OSD title bar.
///
/// Uses `current_window().title_bar()` directly (avoiding `nsh_base::TitleBar`'s async `measure()`
/// inset lag during resize), and yields the right-side Main Menu button slot to the native GTK
/// overlay button hosted in the same `gtk::Overlay` layer as `gtk::WindowControls`.
pub fn osd_header_bar(state: CineState) -> impl IntoElement {
    let win = current_window();
    let area = computed(move || win.title_bar());

    view()
        .w_full()
        .h(px(46.0))
        .flex()
        .flex_row()
        .items_center()
        .window_drag(true)
        .bg_linear_to_b()
        .gradient_from(move || {
            if state.idle.get() {
                c_rgba(0x000000, 0.0)
            } else {
                c_rgba(0x000000, 0.42)
            }
        })
        .gradient_to(c_rgba(0x000000, 0.0))
        .on_mouse_enter(move |_: &MouseEvent| {
            state.osd_hovered.set(true);
            state.osd_visible.set(true);
        })
        .on_mouse_leave(move |_: &MouseEvent| {
            state.osd_hovered.set(false);
            if !state.idle.get_untracked() {
                state.bump_osd();
            }
        })
        .child(
            view()
                .w_full()
                .h(px(46.0))
                .pl(move || px(area.get().left.0 + 8.0))
                .pr(move || {
                    if state.fullscreen.get() {
                        px(44.0)
                    } else {
                        px(area.get().right.0 + 8.0)
                    }
                })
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
                        .gap(px(4.0))
                        .child(when(
                            move || !state.idle.get(),
                            move || {
                                view()
                                    .h(px(34.0))
                                    .px(px(10.0))
                                    .rounded_lg()
                                    .bg(move || {
                                        if state.active_popover.get() == ActivePopover::OpenMenu {
                                            c_rgba(0xFFFFFF, 0.20)
                                        } else {
                                            c_rgba(0xFFFFFF, 0.0)
                                        }
                                    })
                                    .hover(|s| s.bg(c_rgba(0xFFFFFF, 0.18)))
                                    .active(|s| s.bg(c_rgba(0xFFFFFF, 0.28)))
                                    .flex()
                                    .flex_row()
                                    .items_center()
                                    .gap(px(5.0))
                                    .cursor_pointer()
                                    .role(AccessibilityRole::Button)
                                    .label(state.t("Open"))
                                    .on_press(move |_: &PressEvent| {
                                        state.toggle_popover(ActivePopover::OpenMenu);
                                    })
                                    .child(
                                        text(move || state.t("Open"))
                                            .text_size(px(14.5))
                                            .font_weight(FontWeight::BOLD)
                                            .text_color(c_rgb(0xFFFFFF)),
                                    )
                                    .child(icon(Icon::ChevronDown, 13.0))
                            },
                        )),
                )
                // Center: Window / media title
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
                            .text_size(px(14.5))
                            .font_weight(FontWeight::BOLD)
                            .text_color(c_rgb(0xFFFFFF))
                            .truncate(),
                        ),
                )
                // Right: Reserve space when native GTK overlay menu button is mounted alongside
                // `gtk::WindowControls`; render NSH button fallback in headless/non-GTK runs.
                .child(dynamic(move || {
                    if state.native_menu_mounted.get() {
                        view()
                            .w(px(34.0))
                            .h(px(34.0))
                            .pointer_events(PointerEvents::None)
                            .into_element()
                    } else {
                        osd_icon_button(
                            icon(Icon::Menu, 17.0),
                            state.t("Main Menu"),
                            move || state.active_popover.get() == ActivePopover::MainMenu,
                            move || state.toggle_popover(ActivePopover::MainMenu),
                        )
                        .into_element()
                    }
                })),
        )
}
