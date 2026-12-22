//! Modal dialogs router powered by `nsh-longbridge::Dialog` and `nsh-longbridge::Sheet`:
//! Open URL, Playlist Bottom Sheet, Watch History, Preferences, Keyboard Shortcuts, and About.

mod about;
mod history;
mod open_url;
mod playlist;
mod preferences;
mod shortcuts;

use nsh_core::prelude::*;
use nsh_longbridge::{
    DialogContentElement, DialogEvent, SheetEvent, dialog, dialog_content, sheet, sheet_content,
};

use crate::state::{ActiveModal, CineState};

/// Returns a chromeless `DialogContent` wrapper whose inner panel matches `max_w` with zero
/// extra padding, border, or shadow so Cine NSH's `dialog_card(...)` owns the single dark surface.
fn bare_dialog_content(max_w: f32) -> DialogContentElement {
    dialog_content()
        .show_close_button(false)
        .style(move |s| {
            s.p(px(0.0))
                .gap(px(0.0))
                .w_full()
                .max_w(px(max_w))
                .bg(c_rgba_clear())
                .border(px(0.0))
                .border_color(c_rgba_clear())
                .shadow(Vec::new())
        })
}

/// Renders the active modal dialog or bottom sheet via `nsh-longbridge`'s native modal layers
/// (bringing focus trapping, Escape/backdrop dismissal, focus restoration, and enter/exit motion).
pub fn active_modal_layer(state: CineState) -> AnyElement {
    view()
        // Open / Add URL Dialog
        .child(
            dialog()
                .open(move || Some(matches!(state.active_modal.get(), ActiveModal::OpenUrl { .. })))
                .accessibility_label(move || {
                    let append = matches!(
                        state.active_modal.get(),
                        ActiveModal::OpenUrl { append: true }
                    );
                    Some(SharedString::from(
                        state.t(if append { "Add URL" } else { "Open URL" }),
                    ))
                })
                .on_open_change(move |e: &DialogEvent| {
                    if let DialogEvent::OpenChange(false, _) = e
                        && matches!(state.active_modal.get_untracked(), ActiveModal::OpenUrl { .. })
                    {
                        state.close_modal();
                    }
                })
                .child(bare_dialog_content(450.0).child(dynamic(move || {
                    let append = matches!(
                        state.active_modal.get(),
                        ActiveModal::OpenUrl { append: true }
                    );
                    open_url::open_url_dialog(state, append).into_element()
                }))),
        )
        // Playlist Bottom Sheet
        .child(
            sheet()
                .open(move || Some(state.active_modal.get() == ActiveModal::Playlist))
                .close_on_swipe(true)
                .accessibility_label(move || Some(SharedString::from(state.t("Playlist"))))
                .on_open_change(move |e: &SheetEvent| {
                    if let SheetEvent::OpenChange(false, _) = e
                        && state.active_modal.get_untracked() == ActiveModal::Playlist
                    {
                        state.close_modal();
                    }
                })
                .child(
                    sheet_content()
                        .side(Placement::Bottom)
                        .show_close_button(false)
                        .style(|s| {
                            s.p(px(0.0))
                                .gap(px(0.0))
                                .items_center()
                                .bg(c_rgba_clear())
                                .border_t(px(0.0))
                                .border_color(c_rgba_clear())
                                .shadow(Vec::new())
                        })
                        .child(playlist::playlist_sheet(state)),
                ),
        )
        // Watch History Dialog
        .child(
            dialog()
                .open(move || Some(state.active_modal.get() == ActiveModal::History))
                .accessibility_label(move || Some(SharedString::from(state.t("Watch History"))))
                .on_open_change(move |e: &DialogEvent| {
                    if let DialogEvent::OpenChange(false, _) = e
                        && state.active_modal.get_untracked() == ActiveModal::History
                    {
                        state.close_modal();
                    }
                })
                .child(bare_dialog_content(514.0).child(history::history_dialog(state))),
        )
        // Preferences Dialog
        .child(
            dialog()
                .open(move || Some(state.active_modal.get() == ActiveModal::Preferences))
                .accessibility_label(move || Some(SharedString::from(state.t("Preferences"))))
                .on_open_change(move |e: &DialogEvent| {
                    if let DialogEvent::OpenChange(false, _) = e
                        && state.active_modal.get_untracked() == ActiveModal::Preferences
                    {
                        state.close_modal();
                    }
                })
                .child(bare_dialog_content(514.0).child(preferences::preferences_dialog(state))),
        )
        // Keyboard Shortcuts Dialog
        .child(
            dialog()
                .open(move || Some(state.active_modal.get() == ActiveModal::Shortcuts))
                .accessibility_label(move || {
                    Some(SharedString::from(state.t("Keyboard Shortcuts")))
                })
                .on_open_change(move |e: &DialogEvent| {
                    if let DialogEvent::OpenChange(false, _) = e
                        && state.active_modal.get_untracked() == ActiveModal::Shortcuts
                    {
                        state.close_modal();
                    }
                })
                .child(bare_dialog_content(540.0).child(shortcuts::shortcuts_dialog(state))),
        )
        // About Cine NSH Dialog
        .child(
            dialog()
                .open(move || Some(state.active_modal.get() == ActiveModal::About))
                .accessibility_label(move || Some(SharedString::from(state.t("About Cine NSH"))))
                .on_open_change(move |e: &DialogEvent| {
                    if let DialogEvent::OpenChange(false, _) = e
                        && state.active_modal.get_untracked() == ActiveModal::About
                    {
                        state.close_modal();
                    }
                })
                .child(bare_dialog_content(420.0).child(about::about_dialog(state))),
        )
        .into_element()
}

fn c_rgba_clear() -> Hsla {
    rgb(0x000000).to_hsla().opacity(0.0)
}
