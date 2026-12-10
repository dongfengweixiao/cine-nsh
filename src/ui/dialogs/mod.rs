//! Modal dialogs router: Open URL, Playlist Bottom Sheet, Watch History,
//! Preferences, Keyboard Shortcuts, and About Cine H.

mod about;
mod history;
mod open_url;
mod playlist;
mod preferences;
mod shortcuts;

use nsh_core::prelude::*;

use crate::{
    state::{ActiveModal, CineState},
    ui::components::{bottom_sheet_shell, modal_shell},
};

/// Renders the active modal dialog above the video & OSD layers.
pub fn active_modal_layer(state: CineState) -> AnyElement {
    dynamic(move || match state.active_modal.get() {
        ActiveModal::None => view().into_element(),
        ActiveModal::OpenUrl { append } => {
            modal_shell(state, open_url::open_url_dialog(state, append)).into_element()
        }
        ActiveModal::Playlist => {
            bottom_sheet_shell(state, playlist::playlist_sheet(state)).into_element()
        }
        ActiveModal::History => modal_shell(state, history::history_dialog(state)).into_element(),
        ActiveModal::Preferences => {
            modal_shell(state, preferences::preferences_dialog(state)).into_element()
        }
        ActiveModal::Shortcuts => {
            modal_shell(state, shortcuts::shortcuts_dialog(state)).into_element()
        }
        ActiveModal::About => modal_shell(state, about::about_dialog(state)).into_element(),
    })
}
