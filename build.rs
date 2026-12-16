//! Windows: link against the SDL2 libraries downloaded by scripts/setup-sdl2-windows.ps1.
//! On other systems SDL2 comes from the system packages.
use std::path::PathBuf;

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let manifest_dir = std::env::var("CARGO_MANIFEST_DIR").expect("set by Cargo");
        let lib_dir = PathBuf::from(manifest_dir).join("sdl2").join("lib");
        println!("cargo:rerun-if-changed={}", lib_dir.display());
        if lib_dir.exists() {
            println!("cargo:rustc-link-search=native={}", lib_dir.display());
        }
    }
}
