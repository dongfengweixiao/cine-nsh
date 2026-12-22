//! Cine NSH — Video player built with Rust, NSH (Native Shell), and libmpv.

#![cfg_attr(
    all(target_os = "windows", not(debug_assertions)),
    windows_subsystem = "windows"
)]

use std::path::PathBuf;

use cine_nsh::{
    CineApp,
    config::{APP_ID, APP_NAME},
    mpv_component::register_mpv_component,
};

fn parse_cli_args() -> (Vec<String>, Option<PathBuf>) {
    let mut initial_files = Vec::new();
    let mut screenshot_path = None;
    let mut args = std::env::args().skip(1);
    let mut after_double_dash = false;
    while let Some(arg) = args.next() {
        if after_double_dash {
            initial_files.push(arg);
            continue;
        }
        if arg == "--" {
            after_double_dash = true;
        } else if arg == "--screenshot" {
            if let Some(path) = args.next() {
                screenshot_path = Some(PathBuf::from(path));
            }
        } else if let Some(path) = arg.strip_prefix("--screenshot=") {
            if !path.is_empty() {
                screenshot_path = Some(PathBuf::from(path));
            }
        } else if arg == "-n" || arg == "--new-window" {
            // Accepted for CLI parity with original Cine.
        } else if !arg.starts_with('-') {
            initial_files.push(arg);
        }
    }
    (initial_files, screenshot_path)
}

#[cfg(target_os = "linux")]
fn main() -> nsh_platform_linux::gtk4::glib::ExitCode {
    use nsh_platform_linux::{AppOptions, AppSource, Appearance, Limits, Root, run_app};

    let _ = env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info"))
        .try_init();

    // Ensure GTK 4 uses the GL renderer for libmpv GLArea interop.
    if std::env::var_os("GSK_RENDERER").is_none() {
        // SAFETY: called at process startup before any threads are spawned.
        unsafe {
            std::env::set_var("GSK_RENDERER", "gl");
        }
    }
    if std::env::var_os("PIPEWIRE_PROPS").is_none() {
        unsafe {
            std::env::set_var(
                "PIPEWIRE_PROPS",
                format!(r#"{{application.icon-name="{APP_ID}"}}"#),
            );
        }
    }

    let (initial_files, screenshot_path) = parse_cli_args();
    let is_screenshot = screenshot_path.is_some();
    let app_id = if is_screenshot {
        format!("{APP_ID}.Shot{}", std::process::id())
    } else {
        APP_ID.to_owned()
    };

    let options = AppOptions {
        app_id: app_id.clone(),
        title: APP_NAME.to_owned(),
        size: (960, 600),
        appearance: Appearance::Dark,
        limits: Limits::standalone(),
        background: is_screenshot,
        fps: std::env::var_os("NSH_FPS").is_some_and(|v| v == "1"),
        ..AppOptions::default()
    };

    register_mpv_component(&options.components, initial_files, screenshot_path);

    let root = Root::of::<CineApp>()
        .app_id(app_id)
        .appearance(Appearance::Dark);

    run_app(AppSource::Rust(root), options)
}

#[cfg(target_os = "windows")]
fn main() -> std::process::ExitCode {
    use nsh_platform_windows::{AppOptions, AppSource, Appearance, Limits, Root, run_app};

    let _ = env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info"))
        .try_init();

    let (initial_files, screenshot_path) = parse_cli_args();
    let app_id = APP_ID.to_owned();

    let options = AppOptions {
        app_id: app_id.clone(),
        title: APP_NAME.to_owned(),
        size: (960, 600),
        appearance: Appearance::Dark,
        limits: Limits::standalone(),
        ..AppOptions::default()
    };

    register_mpv_component(&options.components, initial_files, screenshot_path);

    let root = Root::of::<CineApp>()
        .app_id(app_id)
        .appearance(Appearance::Dark);

    run_app(AppSource::Rust(root), options)
}

#[cfg(target_os = "macos")]
fn main() -> std::process::ExitCode {
    use nsh_platform_macos::{AppOptions, AppSource, Appearance, Limits, Root, run_app};

    let _ = env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info"))
        .try_init();

    let (initial_files, screenshot_path) = parse_cli_args();
    let app_id = APP_ID.to_owned();

    let options = AppOptions {
        app_id: app_id.clone(),
        title: APP_NAME.to_owned(),
        size: (960, 600),
        appearance: Appearance::Dark,
        limits: Limits::standalone(),
        ..AppOptions::default()
    };

    register_mpv_component(&options.components, initial_files, screenshot_path);

    let root = Root::of::<CineApp>()
        .app_id(app_id)
        .appearance(Appearance::Dark);

    run_app(AppSource::Rust(root), options)
}
