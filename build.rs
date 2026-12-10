use std::path::PathBuf;

fn main() {
    println!("cargo:rerun-if-env-changed=MPV_LIB_DIR");

    let target_os = std::env::var("CARGO_CFG_TARGET_OS").unwrap_or_default();
    match target_os.as_str() {
        "linux" => {
            if let Ok(dir) = std::env::var("MPV_LIB_DIR") {
                println!("cargo:rustc-link-search=native={dir}");
                println!("cargo:rustc-link-lib=mpv");
            } else {
                pkg_config::Config::new()
                    .probe("mpv")
                    .expect("libmpv development files not found (install mpv / libmpv-dev)");
            }
            println!("cargo:rustc-link-lib=EGL");
            println!("cargo:rustc-link-lib=GL");
        }
        "macos" => {
            if let Ok(dir) = std::env::var("MPV_LIB_DIR") {
                println!("cargo:rustc-link-search=native={dir}");
                println!("cargo:rustc-link-lib=mpv");
            } else if pkg_config::Config::new().probe("mpv").is_err() {
                for candidate in ["/opt/homebrew/lib", "/usr/local/lib"] {
                    if PathBuf::from(candidate).exists() {
                        println!("cargo:rustc-link-search=native={candidate}");
                    }
                }
                println!("cargo:rustc-link-lib=mpv");
            }
            println!("cargo:rustc-link-lib=framework=AppKit");
            println!("cargo:rustc-link-lib=framework=CoreGraphics");
            println!("cargo:rustc-link-lib=framework=QuartzCore");
        }
        "windows" => {
            if let Ok(dir) = std::env::var("MPV_LIB_DIR") {
                println!("cargo:rustc-link-search=native={dir}");
                println!("cargo:rustc-link-lib=mpv");
            } else if pkg_config::Config::new().probe("mpv").is_err() {
                println!("cargo:rustc-link-lib=mpv");
            }
        }
        _ => {
            pkg_config::Config::new()
                .probe("mpv")
                .expect("libmpv development files not found");
        }
    }
}
