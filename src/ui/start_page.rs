//! Cine start page shown when no media is loaded (`idle-active == true`).

use nsh_core::prelude::*;

use crate::{
    state::{ActiveModal, CineState},
    ui::{
        icons::{Icon, app_logo, icon},
        theme::{
            ACCENT, ACCENT_HOVER, BG_CANVAS, TEXT_PRIMARY, TEXT_SECONDARY, c_rgb,
            primary_pill_button, secondary_pill_button,
        },
    },
};

pub fn start_page(state: CineState) -> View {
    view()
        .absolute()
        .inset_0()
        .bg(c_rgb(BG_CANVAS))
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .gap(px(16.0))
        .p(px(28.0))
        .child(app_logo(96.0))
        .child(
            view()
                .flex()
                .flex_col()
                .items_center()
                .gap(px(6.0))
                .child(
                    text("Cine")
                        .text_size(px(28.0))
                        .font_weight(FontWeight::BOLD)
                        .text_color(c_rgb(TEXT_PRIMARY)),
                )
                .child(
                    text("Drag and drop files here")
                        .text_size(px(14.0))
                        .text_color(c_rgb(TEXT_SECONDARY)),
                ),
        )
        .child(
            view()
                .w(px(230.0))
                .flex()
                .flex_col()
                .gap(px(10.0))
                .pt(px(8.0))
                .child(
                    view()
                        .w_full()
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap(px(8.0))
                        .child(
                            primary_pill_button("Open…", move || state.prompt_open_files(false))
                                .flex_1(),
                        )
                        .child(
                            view()
                                .w(px(40.0))
                                .h(px(40.0))
                                .rounded_full()
                                .bg(c_rgb(ACCENT))
                                .hover(|s| s.bg(c_rgb(ACCENT_HOVER)))
                                .active(|s| s.bg(c_rgb(0x276EC4)))
                                .flex()
                                .items_center()
                                .justify_center()
                                .cursor_pointer()
                                .role(AccessibilityRole::Button)
                                .label("Watch History")
                                .on_press(move |_: &PressEvent| {
                                    state.open_modal(ActiveModal::History);
                                })
                                .child(icon(Icon::History, 18.0)),
                        ),
                )
                .child(
                    secondary_pill_button("Open Folder", move || state.prompt_open_folder(false))
                        .w_full(),
                )
                .child(
                    secondary_pill_button("Open URL", move || {
                        state.open_modal(ActiveModal::OpenUrl { append: false });
                    })
                    .w_full(),
                ),
        )
}
