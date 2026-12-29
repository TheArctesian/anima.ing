//! Registers the native package without exposing plugin commands to the web view: the shell's commands call it.

fn main() {
    tauri_plugin::Builder::new(&[]).ios_path("ios").build();
    // The engine unpacks the picture with the zlib of the system; the static Swift library does not carry the link.
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("ios") {
        println!("cargo:rustc-link-lib=z");
    }
}
