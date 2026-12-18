//! Model changes use the same bounded request registry and cancellation as Chat.
use anima_cli::model_address::agent::direct::manage::{Action, run};
use serde::Deserialize;
use tauri::{Runtime, Webview, ipc::Channel};
use uuid::Uuid;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Change {
    origin: String,
    request_id: Uuid,
    model: String,
    action: Action,
    confirmed: bool,
}

#[tauri::command]
pub async fn model_chat_manage<R: Runtime>(
    webview: Webview<R>,
    input: Change,
    on_event: Channel<u64>,
) -> Result<bool, String> {
    super::main_view(&webview)?;
    super::selected_origin(&input.origin)?;
    let (_request, stopped) = super::start(input.request_id)?;
    let answer = run(&input.model, input.action, input.confirmed, |percent| {
        on_event.send(percent).is_ok()
    });
    tokio::select! {
        result = answer => result.map(|()| true).map_err(|error| error.to_string()),
        _ = stopped => Ok(false),
    }
}
