//! Headless NSH integration tests driving `CinePlayer` through `nsh_testing::Headless`.

use cine_nsh::CinePlayer;
use nsh_core::platform::Os;
use nsh_engine::EngineConfig;
use nsh_testing::{Headless, WAIT, windowed_root};

fn start_cine() -> Headless {
    let mut config = EngineConfig::new(windowed_root::<CinePlayer>());
    config.environment.os = Os::Linux;
    let mut app = Headless::start(config).expect("start headless CinePlayer");
    app.first_render().expect("first render");
    app
}

#[test]
fn start_page_renders_core_actions() {
    let mut app = start_cine();
    app.wait_for("Cine").expect("Cine title");
    app.wait_for("Drag and drop files here")
        .expect("drag and drop hint");
    app.wait_for("Open…").expect("Open button");
    app.wait_for("Open Folder").expect("Open Folder button");
    app.wait_for("Open URL").expect("Open URL button");
}

#[test]
fn open_url_dialog_opens_and_closes() {
    let mut app = start_cine();
    app.wait_for("Open URL").unwrap();
    app.press("Open URL").unwrap();
    app.wait_for("Enter a video stream URL (HTTP/HTTPS, HLS, YouTube via yt-dlp, or local path):")
        .unwrap();
    app.press("Cancel").unwrap();
    app.wait_for_gone(
        "Enter a video stream URL (HTTP/HTTPS, HLS, YouTube via yt-dlp, or local path):",
        WAIT,
    )
    .unwrap();
}

#[test]
fn main_menu_opens_preferences_shortcuts_and_about() {
    let mut app = start_cine();
    app.wait_for("Cine").unwrap();

    // Open Main Menu -> Preferences
    app.press("Main Menu").unwrap();
    app.wait_for("Preferences").unwrap();
    app.press("Preferences").unwrap();
    app.wait_for("Hardware Acceleration").unwrap();
    app.wait_for("Graphics Offload").unwrap();
    app.press("Close").unwrap();
    app.wait_for_gone("Hardware Acceleration", WAIT).unwrap();

    // Open Main Menu -> Keyboard Shortcuts
    app.press("Main Menu").unwrap();
    app.wait_for("Keyboard Shortcuts").unwrap();
    app.press("Keyboard Shortcuts").unwrap();
    app.wait_for("Play / Pause").unwrap();
    app.wait_for("Seek ±5 Seconds").unwrap();
    app.press("Close").unwrap();
    app.wait_for_gone("Seek ±5 Seconds", WAIT).unwrap();

    // Open Main Menu -> About Cine
    app.press("Main Menu").unwrap();
    app.wait_for("About Cine").unwrap();
    app.press("About Cine").unwrap();
    app.wait_for("Rust + NSH (Native Shell) + libmpv").unwrap();
    app.press("Close").unwrap();
}

#[test]
fn watch_history_dialog_opens_from_start_page() {
    let mut app = start_cine();
    app.wait_for("Cine").unwrap();
    app.press("Watch History").unwrap();
    app.wait_for("Watch History").unwrap();
    app.press("Close").unwrap();
}
