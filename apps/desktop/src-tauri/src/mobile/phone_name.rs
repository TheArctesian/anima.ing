//! The name the owner gave this phone, for the join screen and the hub's device list.

/// The phone's own name, or `None` off iOS, when iOS did not answer, or when the name is blank.
pub(crate) async fn read<R: tauri::Runtime>(app: &tauri::AppHandle<R>) -> Option<String> {
    #[cfg(target_os = "ios")]
    {
        use tauri::Manager;
        app.try_state::<tauri_plugin_phone_name::PhoneName<R>>()?
            .read()
            .await
    }
    #[cfg(not(target_os = "ios"))]
    {
        let _ = app;
        None
    }
}

/// The phone's own name for the web view; `null` when there is none to show.
#[tauri::command]
pub async fn phone_name_read<R: tauri::Runtime>(app: tauri::AppHandle<R>) -> Option<String> {
    read(&app).await
}
