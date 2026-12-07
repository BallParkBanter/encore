//! Compiles `data/resources/encore.gresource.xml` (style sheet, start screen picture, app
//! icon) with GLib's `glib-compile-resources`, and bakes in the git hash and build date
//! (`nura_build::emit`, read with `nura_ui::build_info!()`).
use std::path::PathBuf;
use std::process::Command;

fn main() {
    nura_build::emit();
    let manifest = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").unwrap());
    let res = manifest.join("data/resources");
    let xml = res.join("encore.gresource.xml");
    let out = PathBuf::from(std::env::var("OUT_DIR").unwrap()).join("encore.gresource");
    println!("cargo:rerun-if-changed={}", res.display());
    println!("cargo:rerun-if-changed={}", manifest.join("data/icons").display());
    let status = Command::new("glib-compile-resources")
        .arg("--sourcedir")
        .arg(&res)
        .arg("--target")
        .arg(&out)
        .arg(&xml)
        .status()
        .expect("glib-compile-resources not found (install libglib2.0-dev-bin)");
    assert!(status.success(), "glib-compile-resources failed");
}
