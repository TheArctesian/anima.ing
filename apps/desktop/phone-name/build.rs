//! Registers the native package without exposing plugin commands to the web view: the shell's `phone_name_read` calls it.

fn main() {
    tauri_plugin::Builder::new(&[]).ios_path("ios").build();
}
