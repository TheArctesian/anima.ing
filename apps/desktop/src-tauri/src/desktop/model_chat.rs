//! Desktop IPC for the local model backend. Request IDs belong to the main web view.

use std::collections::HashMap;
use std::sync::{LazyLock, Mutex};
use std::time::Duration;

use anima_cli::hub::{Hub, Origin, Token, TokenKind};
use anima_cli::model_address::agent::direct;
use anima_cli::model_address::chat::{self, ChatMessage};
use serde::{Deserialize, Serialize};
use tauri::ipc::Channel;
use tauri::{Runtime, Webview};
use tokio::sync::oneshot;
use uuid::Uuid;
use zeroize::Zeroizing;

mod chatgpt;
mod claude;
pub mod endpoints;
pub mod manage;
mod memory;
mod program;

type Waiting = HashMap<Uuid, Option<oneshot::Sender<()>>>;
static REQUESTS: LazyLock<Mutex<Waiting>> = LazyLock::new(|| Mutex::new(HashMap::new()));

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ChatInput {
    origin: String,
    model: String,
    messages: Vec<ChatMessage>,
    #[serde(flatten)]
    options: chat::ChatOptions,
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

// Windows share the system store. Let the second window see the completed write.
static REGISTRATION: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

async fn ensure_registration(origin: &Origin) -> Result<(), String> {
    let _guard = REGISTRATION.lock().await;
    if chat::has_registration(origin.clone())
        .await
        .map_err(|error| error.to_string())?
    {
        return Ok(());
    }
    let address = origin.as_text();
    let device = tokio::task::spawn_blocking(move || {
        let home = crate::link::daemon_home()?;
        crate::daemon::location::enrolled_device(&home, &address).ok()
    })
    .await
    .map_err(|_| "Could not check this computer's enrolment.")?
    .ok_or("Register the model address for this hub first.")?;
    let access = crate::keystore::access_token_read(origin.as_text())
        .await
        .map_err(
            |_| "The operating system key store could not access the model-address credential.",
        )?
        .and_then(|text| Token::new(Zeroizing::new(text)))
        .filter(|token| token.kind() == TokenKind::Login)
        .ok_or("Sign in to register this computer for Chat.")?;
    let operator =
        Hub::new(origin.clone(), Some(access)).map_err(|_| "The selected hub is unavailable.")?;
    chat::first_registration(&operator, device)
        .await
        .map_err(|error| error.to_string())
}

#[tauri::command]
pub async fn model_chat_models<R: Runtime>(
    webview: Webview<R>,
    origin: String,
    check_model: Option<String>,
    codex: Option<bool>,
) -> Result<serde_json::Value, String> {
    main_view(&webview)?;
    let origin = selected_origin(&origin)?;
    if let Some(model) = check_model {
        if !direct::reserved(&model) {
            ensure_registration(&origin).await?;
        }
        anima_cli::model_address::agent::check(origin, model, codex.unwrap_or_default())
            .await
            .map_err(|error| error.to_string())?;
        return Ok(serde_json::json!({"tools":true}));
    }
    // First registration may already have issued a credential. Let it finish
    // writing to the system store even if the picker returns direct models first.
    let registered = tokio::spawn(async move {
        ensure_registration(&origin).await?;
        chat::models(origin)
            .await
            .map_err(|error| error.to_string())
    });
    let mut rows = direct::inventory().await;
    let hub = if rows.is_empty() {
        registered.await
    } else {
        let Ok(answer) = tokio::time::timeout(Duration::from_secs(2), registered).await else {
            return Ok(memory::inventory(rows).await);
        };
        answer
    };
    match hub.unwrap_or_else(|_| Err("The hub does not answer.".into())) {
        Ok(answer) => {
            if let Some(list) = answer["data"].as_array() {
                rows.extend(
                    list.iter()
                        .filter(|v| v["id"].as_str().is_some_and(|id| !direct::reserved(id)))
                        .cloned(),
                );
            }
        }
        Err(error) if rows.is_empty() => return Err(error),
        Err(_) => {}
    }
    Ok(memory::inventory(rows).await)
}

/// The models that the person can use through a sign-in of their own on this computer.
#[tauri::command]
pub async fn model_chat_accounts<R: Runtime>(
    webview: Webview<R>,
) -> Result<serde_json::Value, String> {
    main_view(&webview)?;
    let (mut rows, chatgpt) = tokio::join!(claude::models(), chatgpt::models());
    rows.extend(chatgpt);
    Ok(serde_json::json!({"data": rows}))
}

/// Streams the answer of a model that the person reaches through a sign-in of their own.
async fn from_account(
    input: ChatInput,
    emit: impl Fn(String) -> bool,
) -> Result<(), program::Refusal> {
    let images = input.options.into_images().map_err(|_| "account_input")?;
    if let Some(model) = chatgpt::target(&input.model) {
        return chatgpt::send(model, input.messages, &images, emit).await;
    }
    let model = claude::target(&input.model).ok_or("account_model")?;
    claude::send(model, input.messages, &images, emit).await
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
    if claude::reserved(&input.model) || chatgpt::target(&input.model).is_some() {
        let answer = from_account(input, |text| on_event.send(ChatChunk::Text(text)).is_ok());
        return tokio::select! {
            result = answer => result.map_err(|code| {
                let _sent = on_event.send(ChatChunk::Progress(code));
                "The provider could not answer.".into()
            }),
            _ = stopped => Ok(()),
        };
    }
    let answer = chat::send_with_progress(
        (origin, input.model, input.messages),
        input.options,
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
