//! Headless NSH integration tests driving `CinePlayer` through `nsh_testing::Headless`.

use cine_nsh::{
    CinePlayer,
    config::{HistoryDayGroup, WatchHistoryEntry},
    state::{ActiveModal, CineState, PlaylistItem},
    ui::{
        controls::{active_popover_layer, osd_controls_bar, seek_hover_tooltip_layer},
        dialogs::active_modal_layer,
    },
};
use std::sync::{
    Arc, OnceLock,
    atomic::{AtomicUsize, Ordering},
};

use nsh_core::{
    Command, EventKind, EventPayload, MountItem, MouseEvent, PressEvent, ViewKind,
    desktop::{DesktopCommand, WindowMode, WindowRequest},
    geometry::point,
    keymap::Modifiers,
    platform::{Languages, Locale, Os},
    prelude::*,
};
use serde_json::json;
use nsh_engine::EngineConfig;
use nsh_testing::{Headless, WAIT, windowed_root};

fn ensure_isolated_test_config_dir() {
    static INIT: OnceLock<std::path::PathBuf> = OnceLock::new();
    let _ = INIT.get_or_init(|| {
        let dir = std::env::temp_dir().join(format!("cine-nsh-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let _ = std::fs::create_dir_all(&dir);
        // SAFETY: initialized once before any CineState reads `CINE_CONFIG_DIR`.
        unsafe {
            std::env::set_var("CINE_CONFIG_DIR", &dir);
        }
        dir
    });
}

fn start_cine() -> Headless {
    ensure_isolated_test_config_dir();
    let mut config = EngineConfig::new(windowed_root::<CinePlayer>());
    config.environment.os = Os::Linux;
    let mut app = Headless::start(config).expect("start headless CinePlayer");
    app.first_render().expect("first render");
    app
}

#[test]
fn start_page_renders_core_actions() {
    let mut app = start_cine();
    app.wait_for("Cine NSH").expect("Cine NSH title");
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
    app.wait_for("Cine NSH").unwrap();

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

    // Open Main Menu -> About Cine NSH
    app.press("Main Menu").unwrap();
    app.wait_for("About Cine NSH").unwrap();
    app.press("About Cine NSH").unwrap();
    app.wait_for("1.9.3").unwrap();
    app.wait_for("io.github.dongfengweixiao.cine_nsh").unwrap();
    app.wait_for("Rust + NSH (Native Shell) + libmpv").unwrap();
    app.press("Close").unwrap();
}

#[test]
fn watch_history_dialog_opens_from_start_page() {
    let mut app = start_cine();
    app.wait_for("Cine NSH").unwrap();
    app.press("Watch History").unwrap();
    app.wait_for("Watch History").unwrap();
    app.press("Close").unwrap();
}

#[component]
fn PlaylistFixture() -> impl IntoElement {
    ensure_isolated_test_config_dir();
    cine_nsh::ui::theme::apply_cine_theme_scope();
    let state = CineState::new();
    state.idle.set(false);
    state.osd_visible.set(true);
    state.playlist_pos.set(0);
    state.playlist_count.set(3);
    state.playlist.set(vec![
        PlaylistItem::new(
            0,
            "/videos/movie_one.mkv".to_owned(),
            "movie_one".to_owned(),
            true,
        ),
        PlaylistItem::new(
            1,
            "/music/track_two.flac".to_owned(),
            "track_two".to_owned(),
            false,
        ),
        PlaylistItem::new(
            2,
            "https://example.com/live.m3u8".to_owned(),
            "Live Stream".to_owned(),
            false,
        ),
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
        .child(nsh_longbridge::toaster())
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

    // Ensure the 650px Playlist bottom sheet card is horizontally centered inside the 960px window.
    let sheet_card = app
        .screen()
        .layout_nodes()
        .into_iter()
        .find(|n| n.kind == ViewKind::View && (n.bounds.size.width.0 - 650.0).abs() < 2.0)
        .expect("expected 650px playlist sheet card");
    assert!(
        (sheet_card.bounds.origin.x.0 - 155.0).abs() <= 2.0,
        "expected playlist sheet horizontally centered at x=155, got {:?}",
        sheet_card.bounds
    );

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
    // and that `PopoverPanel` matches `options_panel` width (314px) with no horizontal overflow.
    let opt_nodes = app.screen().layout_nodes();
    let opt_scroll = opt_nodes
        .iter()
        .find(|n| format!("{:?}", n.kind) == "Scroll" && n.bounds.size.height.0 > 300.0)
        .expect("expected non-collapsed Options scroll area (>300px)");
    let opt_panel = opt_nodes
        .iter()
        .find(|n| n.id == opt_scroll.parent)
        .expect("expected options_panel parent");
    let popover_panel = opt_nodes
        .iter()
        .find(|n| n.id == opt_panel.parent)
        .expect("expected PopoverPanel parent");
    assert!(
        (popover_panel.bounds.size.width.0 - 314.0).abs() <= 2.0,
        "expected Options PopoverPanel width=314px, got {:?}",
        popover_panel.bounds
    );
    assert!(
        opt_panel.bounds.origin.x.0 + opt_panel.bounds.size.width.0
            <= popover_panel.bounds.origin.x.0 + popover_panel.bounds.size.width.0 + 1.0,
        "expected options_panel ({:?}) to fit inside PopoverPanel ({:?})",
        opt_panel.bounds,
        popover_panel.bounds
    );

    // Aspect Ratio dropdown
    app.press("Select Aspect Ratio").unwrap();
    app.wait_for("16:9").unwrap();
    app.press("16:9").unwrap();
    app.wait_for("16:9").unwrap();
    app.wait_for_gone("2.35:1", WAIT).unwrap();

    // Crop dropdown
    app.press("Select Crop").unwrap();
    app.wait_for("2.35:1").unwrap();
    app.press("2.35:1").unwrap();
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
    ensure_isolated_test_config_dir();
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
    app.wait_for("关于 Cine NSH").unwrap();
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
    ensure_isolated_test_config_dir();
    let mut config = EngineConfig::new(windowed_root::<CinePlayer>());
    config.environment.os = Os::Linux;
    config.viewport = size(px(960.0), px(600.0));
    let mut app = Headless::start(config).expect("start headless CinePlayer");
    app.first_render().expect("first render");
    app.wait_for("Cine NSH").unwrap();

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

    // Find the full-viewport video interaction trigger inside Layer 2 (`ContextMenu` -> trigger `View`).
    let video_surface = app
        .screen()
        .layout_nodes()
        .into_iter()
        .find(|n| n.test_id.as_deref() == Some("cine-video-surface"))
        .expect("expected cine-video-surface interaction view");
    assert!(
        video_surface.bounds.size.width.0 >= 700.0 && video_surface.bounds.size.height.0 >= 400.0,
        "expected full-viewport video click surface, got {:?}",
        video_surface.bounds
    );
    let video_surface_id = video_surface.id;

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
        EventPayload::Press(dbl_event),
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
        EventPayload::Press(dbl_event),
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
    app.wait_for("Cine NSH").unwrap();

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
    app.wait_for("About Cine NSH").unwrap();

    // Ensure no blank trigger node leaked into the Main Menu scroll container above "New Window".
    let menu_nodes = app.screen().layout_nodes();
    let menu_scroll = menu_nodes
        .iter()
        .find(|n| n.kind == ViewKind::Scroll)
        .expect("expected Main Menu scroll container");
    let first_menu_text_y = menu_nodes
        .iter()
        .filter(|n| {
            n.kind == ViewKind::Text
                && n.bounds.origin.x.0 >= menu_scroll.bounds.origin.x.0
                && n.bounds.origin.y.0 >= menu_scroll.bounds.origin.y.0
        })
        .map(|n| n.bounds.origin.y.0)
        .fold(f32::INFINITY, f32::min);
    assert!(
        (first_menu_text_y - menu_scroll.bounds.origin.y.0) <= 8.0,
        "expected first Main Menu item right at top of menu scroll (scroll_y={}, first_text_y={first_menu_text_y})",
        menu_scroll.bounds.origin.y.0
    );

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

#[test]
fn disabled_states_and_open_url_validation() {
    let mut app = start_cine();
    app.wait_for("Cine NSH").unwrap();

    // Open URL dialog: submit button starts disabled until a non-empty URL is entered.
    app.press("Open URL").unwrap();
    app.wait_for("URL").unwrap();
    assert!(
        !app.screen().enabled("Open").unwrap(),
        "expected Open button to be disabled when URL input is empty"
    );
    app.type_text("URL", "https://example.com/movie.mkv").unwrap();
    app.next_change(WAIT).ok();
    assert!(
        app.screen().enabled("Open").unwrap(),
        "expected Open button to enable once URL is entered"
    );
    app.press("Close").unwrap();
    app.wait_for_gone("URL", WAIT).unwrap();

    // Playback bar & Options disabled states (pos = 0 of 3 -> Previous disabled, Next enabled).
    let mut config = EngineConfig::new(windowed_root::<PlaylistFixture>());
    config.environment.os = Os::Linux;
    config.viewport = size(px(960.0), px(720.0));
    let mut bar_app = Headless::start(config).expect("start playlist fixture");
    bar_app.first_render().expect("first render");
    bar_app.wait_for("0:00").unwrap();

    assert!(
        !bar_app.screen().enabled("Previous").unwrap(),
        "expected Previous button disabled at index 0"
    );
    assert!(
        bar_app.screen().enabled("Next").unwrap(),
        "expected Next button enabled when playlist has next item"
    );

    bar_app.press("Options").unwrap();
    bar_app.wait_for("Reset All").unwrap();
    assert!(
        !bar_app.screen().enabled("Reset Rotation").unwrap(),
        "expected Reset Rotation disabled at default 0°"
    );
    bar_app.press("Rotate Right").unwrap();
    bar_app.wait_for("90°").unwrap();
    assert!(
        bar_app.screen().enabled("Reset Rotation").unwrap(),
        "expected Reset Rotation enabled after rotating"
    );
}

#[component]
fn HistoryFixture() -> impl IntoElement {
    ensure_isolated_test_config_dir();
    cine_nsh::ui::theme::apply_cine_theme_scope();
    let state = CineState::new();
    state.history_groups.set(vec![HistoryDayGroup {
        day_key: "2026-12-22".to_owned(),
        display_date: "Today".to_owned(),
        entries: vec![WatchHistoryEntry {
            path: "/videos/demo_clip.mkv".to_owned(),
            title: Some("demo_clip.mkv".to_owned()),
            time: 1_700_000_000,
        }],
    }]);
    state.active_modal.set(ActiveModal::History);

    view()
        .relative()
        .size_full()
        .child(active_modal_layer(state))
        .child(nsh_longbridge::toaster())
}

#[test]
fn watch_history_alert_dialog_clears_history() {
    let mut config = EngineConfig::new(windowed_root::<HistoryFixture>());
    config.environment.os = Os::Linux;
    config.viewport = size(px(960.0), px(640.0));
    let mut app = Headless::start(config).expect("start history fixture");
    app.first_render().expect("first render");

    app.wait_for("Watch History").unwrap();
    app.wait_for("demo_clip").unwrap();
    assert!(
        app.screen().enabled("Clear All").unwrap(),
        "expected Clear All enabled when watch history is non-empty"
    );

    // Open AlertDialog confirmation and Cancel — item remains.
    app.press("Clear All").unwrap();
    app.wait_for("Clear Watch History?").unwrap();
    app.press("Cancel").unwrap();
    app.wait_for_gone("Clear Watch History?", WAIT).unwrap();
    app.wait_for("demo_clip").unwrap();

    // Re-open AlertDialog and confirm destructive Clear All action (`text:Clear All` selects the
    // AlertDialog confirm button rather than the icon-only header button behind the overlay).
    app.press("Clear All").unwrap();
    app.wait_for("Clear Watch History?").unwrap();
    app.press("text:Clear All").unwrap();
    app.wait_for_gone("Clear Watch History?", WAIT).unwrap();
    app.wait_for_gone("demo_clip", WAIT).unwrap();
    assert!(
        !app.screen().enabled("Clear All").unwrap(),
        "expected Clear All disabled after clearing watch history"
    );
}

#[test]
fn preferences_select_number_input_and_color_picker() {
    let mut app = start_cine();
    app.wait_for("Cine NSH").unwrap();

    app.press("Main Menu").unwrap();
    app.wait_for("Preferences").unwrap();
    app.press("Preferences").unwrap();
    app.wait_for("Open New Window for New Files").unwrap();
    app.wait_for("Subtitle Color").unwrap();

    // Cross-platform Select control for Left Click Action.
    app.press("Left Click").unwrap();
    app.wait_for("Focus/Play/Pause").unwrap();
    app.press("Focus/Play/Pause").unwrap();
    app.wait_for("Focus/Play/Pause").unwrap();

    // Cross-platform `nsh-base::ColorPicker` inside Popover for Subtitle Color.
    app.press("Subtitle Color").unwrap();
    let _ = app.next_change(WAIT);
    assert!(app.screen().matches("Hex").unwrap());
    assert!(app.screen().matches("Color").unwrap());
    assert!(app.screen().matches("Hue").unwrap());
    assert!(app.screen().matches("Alpha").unwrap());
}

#[component]
fn ScrubThumbFixture() -> impl IntoElement {
    ensure_isolated_test_config_dir();
    cine_nsh::ui::theme::apply_cine_theme_scope();
    let state = CineState::new();
    state.idle.set(false);
    state.osd_visible.set(true);
    state.is_local_media.set(true);
    state.is_audio_only.set(false);
    state.path.set("/videos/sample.mkv".to_owned());
    state.duration.set(600.0);
    state.video_dwidth.set(1920);
    state.video_dheight.set(1080);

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
        .child(seek_hover_tooltip_layer(state))
}

#[test]
fn seek_hover_scrub_reuses_thumb_native_view_without_recreation() {
    let mut config = EngineConfig::new(windowed_root::<ScrubThumbFixture>());
    config.environment.os = Os::Linux;
    config.viewport = size(px(960.0), px(600.0));
    let mut app = Headless::start(config).expect("start scrub fixture");

    let native_creates = Arc::new(AtomicUsize::new(0));
    let creates_cb = Arc::clone(&native_creates);
    app.observe(move |_tag, batch| {
        for item in &batch.items {
            if matches!(item, MountItem::Create { kind: ViewKind::Native, .. }) {
                creates_cb.fetch_add(1, Ordering::Relaxed);
            }
        }
    });

    app.first_render().expect("first render");
    app.wait_for("10:00").unwrap();

    // Locate the seek bar container (the wide View holding the Slider above the controls row).
    let slider_node = app
        .screen()
        .layout_nodes()
        .into_iter()
        .find(|n| n.kind == ViewKind::View && n.bounds.size.width.0 > 700.0 && n.bounds.size.height.0 <= 26.0)
        .expect("expected seek bar hover track view");

    // Scrub across 5 distinct hover positions along the seek bar.
    for x in [120.0_f32, 240.0, 420.0, 600.0, 740.0] {
        let mut ev = MouseEvent::default();
        ev.position = point(px(x), px(10.0));
        ev.page_position = point(px(x), px(520.0));
        app.engine().control().dispatch_event(
            slider_node.id,
            EventKind::MouseMove,
            EventPayload::Mouse(ev),
        );
        let _ = app.next_change(WAIT);
    }

    // `cine/thumb` must be mounted at most once and updated reactively in-place during scrubbing.
    let total_creates = native_creates.load(Ordering::Relaxed);
    assert!(
        total_creates <= 1,
        "expected seek hover scrub to create cine/thumb at most once (never tear down/recreate), got {total_creates}"
    );
}

#[test]
fn auto_resize_window_sets_window_bounds() {
    let mut app = start_cine();
    app.wait_for("Cine NSH").unwrap();

    let mpv_id = app
        .screen()
        .layout_nodes()
        .into_iter()
        .find(|n| n.kind == ViewKind::Native)
        .expect("expected native cine/mpv node")
        .id;

    // Simulate mpv reporting 1280x720 output dimensions during playback.
    for (name, value) in [
        ("idle-active", json!(false)),
        ("video-out-params/dw", json!(1280)),
        ("video-out-params/dh", json!(720)),
    ] {
        app.engine().control().dispatch_event(
            mpv_id,
            EventKind::NativeEvent,
            EventPayload::Native {
                name: Arc::from("prop"),
                data: json!({ "name": name, "value": value }),
            },
        );
    }
    let _ = app.next_change(WAIT);

    let sent_resize = app.screen().commands().iter().any(|(_, cmd)| {
        matches!(
            cmd,
            Command::Desktop(d)
                if matches!(d.as_ref(), DesktopCommand::Request(WindowRequest::SetBounds(_)))
        )
    });
    assert!(
        sent_resize,
        "expected cross-platform auto_resize_window to issue WindowRequest::SetBounds"
    );
}
