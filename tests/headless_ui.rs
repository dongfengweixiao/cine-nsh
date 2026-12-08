//! Headless NSH integration tests driving `CinePlayer` through `nsh_testing::Headless`.

use cine_nsh::{
    CinePlayer,
    state::{CineState, PlaylistItem},
    ui::{
        controls::{active_popover_layer, osd_controls_bar},
        dialogs::active_modal_layer,
    },
};
use nsh_core::{
    platform::{Languages, Locale, Os},
    prelude::*,
};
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
    app.wait_for("Play/Pause").unwrap();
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

#[component]
fn PlaylistFixture() -> impl IntoElement {
    let state = CineState::new();
    state.idle.set(false);
    state.osd_visible.set(true);
    state.playlist_pos.set(0);
    state.playlist_count.set(3);
    state.playlist.set(vec![
        PlaylistItem {
            index: 0,
            filename: "/videos/movie_one.mkv".to_owned(),
            title: "movie_one".to_owned(),
            playing: true,
        },
        PlaylistItem {
            index: 1,
            filename: "/music/track_two.flac".to_owned(),
            title: "track_two".to_owned(),
            playing: false,
        },
        PlaylistItem {
            index: 2,
            filename: "https://example.com/live.m3u8".to_owned(),
            title: "Live Stream".to_owned(),
            playing: false,
        },
    ]);

    view()
        .relative()
        .size_full()
        .child(
            view()
                .absolute()
                .bottom(px(0.0))
                .left(px(0.0))
                .right(px(0.0))
                .child(osd_controls_bar(state)),
        )
        .child(active_popover_layer(state))
        .child(active_modal_layer(state))
}

#[test]
fn playlist_button_opens_sheet_with_add_search_and_item_actions() {
    let mut config = EngineConfig::new(windowed_root::<PlaylistFixture>());
    config.environment.os = Os::Linux;
    config.viewport = size(px(960.0), px(600.0));
    let mut app = Headless::start(config).expect("start playlist fixture");
    app.first_render().expect("first render");

    // Click Playlist button in the bottom OSD bar (icon button matched by a11y label)
    app.wait_for("0:00").unwrap();
    app.press("Playlist").unwrap();
    app.wait_for("3 items").unwrap();
    app.wait_for("movie_one").unwrap();
    app.wait_for("track_two").unwrap();
    app.wait_for("Live Stream").unwrap();

    // Open the `+` Add dropdown menu
    app.press("Add").unwrap();
    app.wait_for("Add Files").unwrap();
    app.wait_for("Add Folder").unwrap();
    app.wait_for("Add URL").unwrap();
    app.press("Add URL").unwrap();
    app.wait_for("Enter a video stream URL (HTTP/HTTPS, HLS, YouTube via yt-dlp, or local path):")
        .unwrap();
    app.press("Cancel").unwrap();

    // Re-open Playlist and test collapsible SearchBar live filtering
    app.press("Playlist").unwrap();
    app.wait_for("3 items").unwrap();
    app.press("Search").unwrap();
    app.type_text("Search playlist", "track_two").unwrap();
    app.wait_for("1 item").unwrap();
    app.wait_for("track_two").unwrap();

    // Non-matching query displays No Results Found
    app.clear("Search playlist").unwrap();
    app.type_text("Search playlist", "zzz_no_match").unwrap();
    app.wait_for("0 items").unwrap();
    app.wait_for("No Results Found").unwrap();

    // Clear search and open per-row contextual actions
    app.press("Clear Search").unwrap();
    app.wait_for("3 items").unwrap();
    app.press("Item Actions: movie_one").unwrap();
    app.wait_for("Move Down").unwrap();
    app.wait_for("Open Item Location").unwrap();
    app.wait_for("Remove from Playlist").unwrap();

    // Clicking a playlist item triggers playback and closes the sheet
    app.press("track_two").unwrap();
    app.wait_for_gone("3 items", WAIT).unwrap();

    // Re-open and close via Close button
    app.press("Playlist").unwrap();
    app.wait_for("3 items").unwrap();
    app.press("Close").unwrap();
    app.wait_for_gone("3 items", WAIT).unwrap();
}

#[test]
fn options_button_opens_popover_and_controls_mpv_settings() {
    let mut config = EngineConfig::new(windowed_root::<PlaylistFixture>());
    config.environment.os = Os::Linux;
    config.viewport = size(px(960.0), px(720.0));
    let mut app = Headless::start(config).expect("start options fixture");
    app.first_render().expect("first render");

    app.wait_for("0:00").unwrap();
    app.press("Options").unwrap();
    app.wait_for("Reset All").unwrap();
    app.wait_for("Aspect Ratio").unwrap();
    app.wait_for("Crop").unwrap();
    app.wait_for("Playback Speed").unwrap();

    // Ensure the scroll container inside Options has real rendered height (not collapsed to 0px)
    let scroll_heights: Vec<f32> = app
        .screen()
        .layout_nodes()
        .into_iter()
        .filter(|n| format!("{:?}", n.kind) == "Scroll")
        .map(|n| n.bounds.size.height.0)
        .collect();
    assert!(
        scroll_heights.iter().any(|&h| h > 300.0),
        "expected non-collapsed Options scroll area (>300px), got {scroll_heights:?}"
    );

    // Aspect Ratio dropdown
    app.press("Select Aspect Ratio").unwrap();
    app.wait_for("16:9").unwrap();
    app.press("Aspect Ratio: 16:9").unwrap();
    app.wait_for("16:9").unwrap();

    // Crop dropdown
    app.press("Select Crop").unwrap();
    app.wait_for("2.35:1").unwrap();
    app.press("Crop: 2.35:1").unwrap();
    app.wait_for("2.35:1").unwrap();

    // Rotate, Zoom, Subtitle Delay, Playback Speed
    app.press("Rotate Right").unwrap();
    app.wait_for("90°").unwrap();
    app.press("Increase Zoom").unwrap();
    app.wait_for("0.05").unwrap();
    app.press("Increase Subtitle Delay").unwrap();
    app.wait_for("0.1s").unwrap();
    app.press("Increase Playback Speed").unwrap();
    app.wait_for("1.25x").unwrap();

    // Individual reset
    app.press("Reset Rotation").unwrap();
    app.wait_for_gone("90°", WAIT).unwrap();

    // Reset All restores every control to defaults
    app.press("Reset All").unwrap();
    app.wait_for_gone("16:9", WAIT).unwrap();
    app.wait_for_gone("2.35:1", WAIT).unwrap();
    app.wait_for_gone("1.25x", WAIT).unwrap();
    app.wait_for("1.00x").unwrap();

    // Toggle Options button closes popover
    app.press("Options").unwrap();
    app.wait_for_gone("Reset All", WAIT).unwrap();
}

#[test]
fn chinese_locale_localizes_start_page_menus_playlist_and_options() {
    let zh = Locale::parse("zh_CN").unwrap();

    // 1. Start page & Main Menu in Simplified Chinese
    let mut config = EngineConfig::new(windowed_root::<CinePlayer>());
    config.environment.os = Os::Linux;
    config.environment.locale = zh;
    config.environment.locale_settings.languages = Languages::one(zh);
    let mut app = Headless::start(config).expect("start zh_CN CinePlayer");
    app.first_render().expect("first render");

    app.wait_for("将文件拖放至此处").unwrap();
    app.wait_for("打开…").unwrap();
    app.wait_for("打开文件夹").unwrap();
    app.wait_for("打开 URL").unwrap();

    app.press("主菜单").unwrap();
    app.wait_for("偏好设置").unwrap();
    app.wait_for("键盘快捷键").unwrap();
    app.wait_for("关于Cine").unwrap();
    app.press("偏好设置").unwrap();
    app.wait_for("硬件加速").unwrap();
    app.wait_for("图形卸载").unwrap();
    app.press("关闭").unwrap();

    // 2. Playlist & Options in Simplified Chinese
    let mut p_cfg = EngineConfig::new(windowed_root::<PlaylistFixture>());
    p_cfg.environment.os = Os::Linux;
    p_cfg.environment.locale = zh;
    p_cfg.environment.locale_settings.languages = Languages::one(zh);
    p_cfg.viewport = size(px(960.0), px(720.0));
    let mut p_app = Headless::start(p_cfg).expect("start zh_CN PlaylistFixture");
    p_app.first_render().expect("first render");

    p_app.wait_for("0:00").unwrap();
    p_app.press("播放列表").unwrap();
    p_app.wait_for("3 个项目").unwrap();
    p_app.press("添加").unwrap();
    p_app.wait_for("添加文件").unwrap();
    p_app.wait_for("添加文件夹").unwrap();
    p_app.wait_for("添加 URL").unwrap();
    p_app.press("关闭").unwrap();

    p_app.press("选项").unwrap();
    p_app.wait_for("重置全部").unwrap();
    p_app.wait_for("宽高比").unwrap();
    p_app.wait_for("裁剪").unwrap();
    p_app.wait_for("播放速度").unwrap();
}
