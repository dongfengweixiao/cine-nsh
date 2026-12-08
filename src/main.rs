//! Cine — Video player built with Rust, NSH (Native Shell), and libmpv.

use nsh_platform_linux::{AppOptions, AppSource, Appearance, Limits, Root, run_app};

use cine_nsh::{CineApp, mpv_component::register_mpv_component};

fn main() -> nsh_platform_linux::gtk4::glib::ExitCode {
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info")).init();

    // Match original Cine: ensure GTK 4 uses the GL renderer for libmpv GLArea interop.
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
                r#"{application.icon-name="io.github.diegopvlk.Cine"}"#,
            );
        }
    }

    let initial_files: Vec<String> = std::env::args()
        .skip(1)
        .filter(|arg| !arg.starts_with('-'))
        .collect();

    let options = AppOptions {
        app_id: "io.github.diegopvlk.Cine".to_owned(),
        title: "Cine".to_owned(),
        size: (960, 600),
        appearance: Appearance::Dark,
        limits: Limits::standalone(),
        ..AppOptions::default()
    };

    register_mpv_component(&options.components, initial_files);

    let root = Root::of::<CineApp>()
        .app_id("io.github.diegopvlk.Cine")
        .appearance(Appearance::Dark);

    run_app(AppSource::Rust(root), options)
}
