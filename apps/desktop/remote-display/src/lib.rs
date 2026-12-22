//! The screen of a Mac in the iPhone app (RA-084). The native side opens the session's tunnel itself and draws the
//! picture over the web view, so the picture never enters the web view. Only iOS has a native part.

use tauri::Runtime;
use tauri::plugin::{Builder, TauriPlugin};

#[cfg(target_os = "ios")]
mod screens;
#[cfg(target_os = "ios")]
pub use screens::{Area, Message, NotDone, Opening, RemoteDisplay};

#[cfg(target_os = "ios")]
tauri::ios_plugin_binding!(init_plugin_remote_display);

/// The plugin. Register it once, in the mobile application.
#[must_use]
pub fn init<R: Runtime>() -> TauriPlugin<R> {
    Builder::new("remote-display")
        .setup(|app, api| {
            #[cfg(target_os = "ios")]
            {
                use tauri::Manager;
                app.manage(RemoteDisplay::new(
                    api.register_ios_plugin(init_plugin_remote_display)?,
                ));
            }
            #[cfg(not(target_os = "ios"))]
            let _ = (app, api);
            Ok(())
        })
        .build()
}
