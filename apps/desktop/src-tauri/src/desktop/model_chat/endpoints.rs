//! Only the main application view can change local runtime trust.
use anima_cli::model_address::agent::direct::endpoints::{Ports, Request, settings};
use tauri::{Runtime, Webview};

static EDIT: std::sync::Mutex<()> = std::sync::Mutex::new(());

#[tauri::command]
pub async fn model_chat_endpoints<R: Runtime>(
    webview: Webview<R>,
    origin: String,
    input: Request,
) -> Result<Ports, String> {
    super::main_view(&webview)?;
    super::selected_origin(&origin)?;
    tokio::task::spawn_blocking(move || {
        let _guard = EDIT.lock().map_err(|_| "Local model settings are busy.")?;
        settings(input).map_err(|error| error.to_string())
    })
    .await
    .map_err(|_| "Could not access local model settings.")?
}
