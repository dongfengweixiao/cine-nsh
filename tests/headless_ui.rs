//! Headless NSH integration tests driving `CinePlayer` through `nsh_testing::Headless`.

use cine_nsh::{
    CinePlayer,
    state::{CineState, PlaylistItem},
    ui::{
        controls::{active_popover_layer, osd_controls_bar},
        dialogs::active_modal_layer,
    },
};
use std::sync::Arc;

use nsh_core::{
    Command, EventKind, EventPayload, PressEvent, ViewKind,
    desktop::{DesktopCommand, WindowMode, WindowRequest},
    geometry::point,
    keymap::Modifiers,
    platform::{Languages, Locale, Os},
    prelude::*,
};
use serde_json::json;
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
    app.wait_for("Cine H").expect("Cine H title");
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
    app.wait_for("URL").unwrap();
    app.wait_for("Open").unwrap();
    app.press("Close").unwrap();
    app.wait_for_gone("URL", WAIT).unwrap();
}

#[test]
fn main_menu_opens_preferences_shortcuts_and_about() {
    let mut app = start_cine();
    app.wait_for("Cine H").unwrap();

    // Open Main Menu -> verify all 3 sections & open Preferences
    app.press("Main Menu").unwrap();
    app.wait_for("New Window").unwrap();
    app.wait_for("Preferences").unwrap();
    app.wait_for("Save Session and Close").unwrap();
    app.press("Preferences").unwrap();
    app.wait_for("Open New Window for New Files").unwrap();
    app.wait_for("Seek Bar Thumbnail").unwrap();
    app.wait_for("Hardware Acceleration").unwrap();
    app.wait_for("Graphics Offload").unwrap();
    app.press("Close").unwrap();
    app.wait_for_gone("Hardware Acceleration", WAIT).unwrap();

    // Open Main Menu -> Keyboard Shortcuts (with live search & category pills)
    app.press("Main Menu").unwrap();
    app.wait_for("Keyboard Shortcuts").unwrap();
    app.press("Keyboard Shortcuts").unwrap();
    app.wait_for("Play/Pause").unwrap();
    app.wait_for("Seek 5s Backward").unwrap();
    app.type_text("Search shortcuts", "Subtitle Delay").unwrap();
    app.wait_for("Increase Subtitle Delay").unwrap();
    app.press("Close").unwrap();
    app.wait_for_gone("Increase Subtitle Delay", WAIT).unwrap();

    // Open Main Menu -> About Cine H
    app.press("Main Menu").unwrap();
    app.wait_for("About Cine H").unwrap();
    app.press("About Cine H").unwrap();
    app.wait_for("1.9.3").unwrap();
    app.wait_for("io.dongfengweixiao.cine").unwrap();
    app.wait_for("Rust + NSH (Native Shell) + libmpv").unwrap();
    app.press("Close").unwrap();
}

#[test]
fn watch_history_dialog_opens_from_start_page() {
    let mut app = start_cine();
    app.wait_for("Cine H").unwrap();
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
    app.wait_for("URL").unwrap();
    app.press("Close").unwrap();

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
    app.wait_for("0.1").unwrap();
    app.press("Increase Playback Speed").unwrap();
    app.wait_for("1.25").unwrap();

    // Individual reset
    app.press("Reset Rotation").unwrap();
    app.wait_for_gone("90°", WAIT).unwrap();

    // Reset All restores every control to defaults
    app.press("Reset All").unwrap();
    app.wait_for_gone("16:9", WAIT).unwrap();
    app.wait_for_gone("2.35:1", WAIT).unwrap();
    app.wait_for_gone("1.25", WAIT).unwrap();
    app.wait_for("1.00").unwrap();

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
    app.wait_for("关于 Cine H").unwrap();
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

#[test]
fn narrow_window_wraps_all_control_buttons_without_clipping() {
    let mut config = EngineConfig::new(windowed_root::<PlaylistFixture>());
    config.environment.os = Os::Linux;
    config.viewport = size(px(360.0), px(320.0));
    let mut app = Headless::start(config).expect("start narrow PlaylistFixture");
    app.first_render().expect("first render");

    app.wait_for("0:00").unwrap();

    let expected_buttons = [
        "Previous",
        "Play/Pause",
        "Next",
        "Volume",
        "Subtitles",
        "Audio",
        "Shuffle Playlist",
        "Set/Clear A-B Loop Points",
        "Loop",
        "Playlist",
        "Options",
        "Fullscreen",
    ];

    let screen = app.screen();
    let mut play_y = None;
    let mut fullscreen_y = None;

    for label in expected_buttons {
        let layout = screen
            .layout(label)
            .unwrap()
            .unwrap_or_else(|| panic!("expected control button {label:?} to be rendered"));
        let right_edge = layout.bounds.origin.x.0 + layout.bounds.size.width.0;
        assert!(
            layout.bounds.origin.x.0 >= 0.0 && right_edge <= 360.5,
            "control button {label:?} clipped outside 360px viewport: {:?}",
            layout.bounds
        );
        if label == "Play/Pause" {
            play_y = Some(layout.bounds.origin.y.0);
        }
        if label == "Fullscreen" {
            fullscreen_y = Some(layout.bounds.origin.y.0);
        }
    }

    // Wrap-reverse: overflow buttons (Playlist/Options/Fullscreen) sit on the upper row above Play/Pause.
    assert!(
        fullscreen_y.unwrap() + 10.0 < play_y.unwrap(),
        "expected Fullscreen (y={fullscreen_y:?}) to wrap onto the row above Play/Pause (y={play_y:?})"
    );
}

#[test]
fn video_double_click_toggles_fullscreen_without_window_drag() {
    let mut config = EngineConfig::new(windowed_root::<CinePlayer>());
    config.environment.os = Os::Linux;
    config.viewport = size(px(960.0), px(600.0));
    let mut app = Headless::start(config).expect("start headless CinePlayer");
    app.first_render().expect("first render");
    app.wait_for("Cine H").unwrap();

    let mpv_id = app
        .screen()
        .layout_nodes()
        .into_iter()
        .find(|n| n.kind == ViewKind::Native)
        .expect("expected native cine/mpv node")
        .id;

    // Transition out of idle into active playback.
    app.engine().control().dispatch_event(
        mpv_id,
        EventKind::NativeEvent,
        EventPayload::Native {
            name: Arc::from("prop"),
            data: json!({ "name": "idle-active", "value": false }),
        },
    );
    app.wait_for_gone("Drag and drop files here", WAIT).unwrap();

    // Find the full-viewport video interaction layer (sibling directly after `native("cine/mpv")`).
    let nodes = app.screen().layout_nodes();
    let mpv_idx = nodes
        .iter()
        .position(|n| n.id == mpv_id)
        .expect("mpv node index");
    let video_surface_id = nodes[mpv_idx + 1..]
        .iter()
        .find(|n| {
            n.kind == ViewKind::View
                && n.bounds.size.width.0 >= 700.0
                && n.bounds.size.height.0 >= 400.0
        })
        .expect("expected full-viewport video click surface")
        .id;

    let dbl_event = PressEvent {
        position: point(px(300.0), px(240.0)),
        page_position: point(px(300.0), px(240.0)),
        modifiers: Modifiers::default(),
        clicks: 2,
    };

    // Double-click enters video fullscreen (never maximize).
    app.engine().control().dispatch_event(
        video_surface_id,
        EventKind::PressDown,
        EventPayload::Press(dbl_event.clone()),
    );
    app.engine().control().dispatch_event(
        video_surface_id,
        EventKind::Press,
        EventPayload::Press(dbl_event.clone()),
    );
    let _ = app.next_change(WAIT);

    assert!(
        app.screen()
            .sent(&Command::Desktop(Box::new(DesktopCommand::Request(
                WindowRequest::SetMode(WindowMode::FullScreen)
            )))),
        "expected double-click during playback to enter WindowMode::FullScreen"
    );
    assert!(
        !app.screen()
            .sent(&Command::Desktop(Box::new(DesktopCommand::Request(
                WindowRequest::SetMode(WindowMode::Maximized)
            )))),
        "double-click during playback must not maximize the window"
    );

    // Second double-click exits fullscreen back to normal window mode.
    app.engine().control().dispatch_event(
        video_surface_id,
        EventKind::PressDown,
        EventPayload::Press(dbl_event.clone()),
    );
    app.engine().control().dispatch_event(
        video_surface_id,
        EventKind::Press,
        EventPayload::Press(dbl_event),
    );
    let _ = app.next_change(WAIT);

    assert!(
        app.screen()
            .sent(&Command::Desktop(Box::new(DesktopCommand::Request(
                WindowRequest::SetMode(WindowMode::Normal)
            )))),
        "expected second double-click to exit fullscreen back to WindowMode::Normal"
    );
}

#[test]
fn native_overlay_menu_replaces_nsh_button_and_toggles_main_menu() {
    let mut app = start_cine();
    app.wait_for("Cine H").unwrap();

    // Before GTK overlay menu mounts (headless fallback), the NSH Main Menu button is rendered.
    assert!(app.screen().matches("Main Menu").unwrap());

    let mpv_id = app
        .screen()
        .layout_nodes()
        .into_iter()
        .find(|n| n.kind == ViewKind::Native)
        .expect("expected native cine/mpv node")
        .id;

    // Once GTK mounts the overlay menu button alongside WindowControls, the duplicate NSH button disappears.
    app.engine().control().dispatch_event(
        mpv_id,
        EventKind::NativeEvent,
        EventPayload::Native {
            name: Arc::from("native_menu_ready"),
            data: json!({ "mounted": true }),
        },
    );
    app.wait_for_gone("Main Menu", WAIT).unwrap();

    // Clicking the native GTK overlay menu button emits `toggle_main_menu` and opens the Main Menu popover.
    app.engine().control().dispatch_event(
        mpv_id,
        EventKind::NativeEvent,
        EventPayload::Native {
            name: Arc::from("toggle_main_menu"),
            data: json!({}),
        },
    );
    app.wait_for("Preferences").unwrap();
    app.wait_for("Keyboard Shortcuts").unwrap();
    app.wait_for("About Cine H").unwrap();

    // Clicking it again toggles the Main Menu popover closed.
    app.engine().control().dispatch_event(
        mpv_id,
        EventKind::NativeEvent,
        EventPayload::Native {
            name: Arc::from("toggle_main_menu"),
            data: json!({}),
        },
    );
    app.wait_for_gone("Preferences", WAIT).unwrap();
}
