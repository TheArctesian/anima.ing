//! The name the owner gave this iPhone, so the hub lists the phone by it and not by "iPhone" or "localhost".
//! iOS gives it only to an app holding the user-assigned device name entitlement; without it the answer is the model.

use tauri::Runtime;
use tauri::plugin::{Builder, TauriPlugin};

#[cfg(target_os = "ios")]
tauri::ios_plugin_binding!(init_plugin_phone_name);

/// The plugin's handle on iOS.
#[cfg(target_os = "ios")]
pub struct PhoneName<R: Runtime>(tauri::plugin::PluginHandle<R>);

#[cfg(target_os = "ios")]
#[derive(serde::Deserialize)]
struct Answer {
    name: String,
}

#[cfg(target_os = "ios")]
impl<R: Runtime> PhoneName<R> {
    /// The trimmed name, or `None` when iOS did not answer or the name is blank.
    pub async fn read(&self) -> Option<String> {
        let answer = self
            .0
            .run_mobile_plugin_async::<Answer>("read", ())
            .await
            .ok()?;
        let name = answer.name.trim();
        (!name.is_empty()).then(|| name.to_owned())
    }
}

/// The plugin. Register it once, in the mobile application.
#[must_use]
pub fn init<R: Runtime>() -> TauriPlugin<R> {
    Builder::new("phone-name")
        .setup(|app, api| {
            #[cfg(target_os = "ios")]
            {
                use tauri::Manager;
                app.manage(PhoneName(api.register_ios_plugin(init_plugin_phone_name)?));
            }
            #[cfg(not(target_os = "ios"))]
            let _ = (app, api);
            Ok(())
        })
        .build()
}
