fn main() {
    pkg_config::Config::new()
        .probe("mpv")
        .expect("libmpv development files not found (install mpv / libmpv-dev)");
    println!("cargo:rustc-link-lib=EGL");
    println!("cargo:rustc-link-lib=GL");
}
