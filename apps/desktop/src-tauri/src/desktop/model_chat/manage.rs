//! Model changes use the same bounded request registry and cancellation as Chat.
use anima_cli::model_address::agent::direct::manage::{self, Action};
use serde::Deserialize;
use tauri::{Runtime, Webview, ipc::Channel};
use uuid::Uuid;

#[derive(Deserialize)]
#[serde(rename_all = "lowercase")]
enum Engine {
    Ollama,
    LmStudio,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Change {
    origin: String,
    request_id: Uuid,
    model: String,
    runtime: Engine,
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
    let progress = |percent| on_event.send(percent).is_ok();
    let answer = async {
        match input.runtime {
            Engine::Ollama => {
                manage::run(&input.model, input.action, input.confirmed, progress).await
            }
            Engine::LmStudio => {
                manage::studio::run(&input.model, input.action, input.confirmed, progress).await
            }
        }
    };
    tokio::select! {
        result = answer => result.map(|()| true).map_err(|error| error.to_string()),
        _ = stopped => Ok(false),
    }
}
