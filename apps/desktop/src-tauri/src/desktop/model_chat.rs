//! Desktop IPC for the local model backend. Request IDs belong to the main web view.

use std::collections::HashMap;
use std::sync::{LazyLock, Mutex};

use anima_cli::hub::Origin;
use anima_cli::model_address::chat::{self, ChatMessage};
use serde::{Deserialize, Serialize};
use tauri::ipc::Channel;
use tauri::{Runtime, Webview};
use tokio::sync::oneshot;
use uuid::Uuid;

type Waiting = HashMap<Uuid, Option<oneshot::Sender<()>>>;
static REQUESTS: LazyLock<Mutex<Waiting>> = LazyLock::new(|| Mutex::new(HashMap::new()));

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ChatInput {
    origin: String,
    model: String,
    messages: Vec<ChatMessage>,
    request_id: Uuid,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum ChatChunk {
    Text(String),
    Progress(&'static str),
}

struct OwnedRequest(Uuid);

impl Drop for OwnedRequest {
    fn drop(&mut self) {
        if let Ok(mut requests) = REQUESTS.lock() {
            requests.remove(&self.0);
        }
    }
}

fn start(id: Uuid) -> Result<(OwnedRequest, oneshot::Receiver<()>), String> {
    let mut requests = REQUESTS
        .lock()
        .map_err(|_| "Chat is unavailable.".to_owned())?;
    if requests.len() >= 8 || requests.contains_key(&id) {
        return Err("Too many local chats are running.".into());
    }
    let (cancel, stopped) = oneshot::channel();
    requests.insert(id, Some(cancel));
    Ok((OwnedRequest(id), stopped))
}

fn main_view<R: Runtime>(webview: &Webview<R>) -> Result<(), String> {
    crate::web_view::caller(webview.label()).map_err(|_| "This view cannot use model chat.".into())
}

fn selected_origin(text: &str) -> Result<Origin, String> {
    Origin::parse(text).map_err(|_| "The selected hub address is invalid.".into())
}

#[tauri::command]
pub async fn model_chat_models<R: Runtime>(
    webview: Webview<R>,
    origin: String,
    check_model: Option<String>,
) -> Result<serde_json::Value, String> {
    main_view(&webview)?;
    if let Some(model) = check_model {
        anima_cli::model_address::agent::check(selected_origin(&origin)?, model)
            .await
            .map_err(|error| error.to_string())?;
        return Ok(serde_json::json!({"tools":true}));
    }
    chat::models(selected_origin(&origin)?)
        .await
        .map_err(|error| error.to_string())
}

#[tauri::command]
pub async fn model_chat_send<R: Runtime>(
    webview: Webview<R>,
    input: ChatInput,
    on_event: Channel<ChatChunk>,
) -> Result<(), String> {
    main_view(&webview)?;
    let origin = selected_origin(&input.origin)?;
    let (_request, stopped) = start(input.request_id)?;
    let answer = chat::send_with_progress(
        (origin, input.model, input.messages),
        |text| on_event.send(ChatChunk::Text(text)).is_ok(),
        |stage| {
            // A closed channel is also observed by the text callback.
            let _sent = on_event.send(ChatChunk::Progress(stage));
        },
    );
    tokio::select! {
        result = answer => result.map_err(|error| error.to_string()),
        _ = stopped => Ok(()),
    }
}

#[tauri::command]
#[expect(
    clippy::needless_pass_by_value,
    reason = "Tauri supplies the invoking web view as an owned command argument"
)]
pub fn model_chat_cancel<R: Runtime>(webview: Webview<R>, request_id: Uuid) -> Result<(), String> {
    main_view(&webview)?;
    let mut requests = REQUESTS
        .lock()
        .map_err(|_| "Chat is unavailable.".to_owned())?;
    if let Some(cancel) = requests.get_mut(&request_id).and_then(Option::take) {
        let _ = cancel.send(());
    }
    Ok(())
}
