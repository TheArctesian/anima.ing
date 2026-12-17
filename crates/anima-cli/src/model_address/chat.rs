//! Narrow native chat entry points. The web view gets neither the model key nor the hub credential.

use std::sync::Arc;

use http_body_util::BodyExt as _;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::hub::Origin;

use super::command::{inventory_directory, register_first, registered, registered_hub};
use super::policy::{Endpoint, Refusal};
use super::route;
use super::{hub, protocol, usage};

static REQUESTS: std::sync::LazyLock<super::listener::requests::Requests> =
    std::sync::LazyLock::new(Default::default);
const DEFAULT_PORT: u16 = 7342;
const INPUT_LIMIT: usize = 32 << 20;

#[derive(Clone, Copy, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum ChatRole {
    User,
    Assistant,
}

#[derive(Deserialize, Serialize)]
pub struct ChatMessage {
    pub role: ChatRole,
    pub content: String,
}

#[derive(Debug, thiserror::Error)]
#[error("{0}")]
pub struct ChatError(String);

impl From<Refusal> for ChatError {
    fn from(value: Refusal) -> Self {
        Self(value.message.to_owned())
    }
}

pub(super) async fn open(origin: Origin) -> Result<crate::hub::Hub, ChatError> {
    tokio::task::spawn_blocking(move || registered_hub(origin))
        .await
        .map_err(|_| ChatError("The model-address credential could not be read.".into()))?
        .map_err(|error| ChatError(error.to_string()))
}

/// Check the local store before asking the desktop for operator access.
///
/// # Errors
/// A locked or unreadable entry is never treated as a missing registration.
pub async fn has_registration(origin: Origin) -> Result<bool, ChatError> {
    registered(origin)
        .await
        .map_err(|error| ChatError(error.to_string()))
}

/// Request first use only. The device must come from the local daemon enrolment.
///
/// # Errors
/// A previous issue, lost enrolment or store failure needs operator attention.
pub async fn first_registration(
    operator: &crate::hub::Hub,
    device: uuid::Uuid,
) -> Result<(), ChatError> {
    register_first(operator, device)
        .await
        .map_err(|error| ChatError(error.to_string()))
}

/// Lists the models the dedicated device credential can serve.
///
/// # Errors
/// The service or its credential is unavailable.
pub async fn models(origin: Origin) -> Result<Value, ChatError> {
    Ok(json!({ "data": hub::models(&open(origin).await?).await? }))
}

// Cold CUDA kernel preparation can take several minutes. The desktop owns
// a cancellation handle throughout this wait, including before the first byte.
pub(super) fn local_headers() -> hyper::HeaderMap {
    let mut headers = hyper::HeaderMap::new();
    headers.insert("anima-wait", hyper::header::HeaderValue::from_static("900"));
    headers
}

/// Streams text from one local model. Returning false from `emit` cancels the request.
///
/// # Errors
/// The model cannot answer safely, or the reply stream ends before its completion marker.
pub async fn send(
    origin: Origin,
    model: String,
    messages: Vec<ChatMessage>,
    emit: impl FnMut(String) -> bool,
) -> Result<(), ChatError> {
    send_with_progress((origin, model, messages), emit, |_| {}).await
}

/// Deliver bounded status codes independently of generated text.
///
/// # Errors
/// Returns the same error as [`send`].
pub async fn send_with_progress(
    (origin, model, messages): (Origin, String, Vec<ChatMessage>),
    emit: impl FnMut(String) -> bool,
    progress: impl Fn(&'static str) + Sync,
) -> Result<(), ChatError> {
    if messages.is_empty()
        || messages
            .iter()
            .map(|message| message.content.len())
            .sum::<usize>()
            > INPUT_LIMIT
    {
        return Err(Refusal::BODY_INVALID.into());
    }
    if super::agent::direct::reserved(&model) {
        let (_, name) = super::agent::direct::target(&model).ok_or(Refusal::UNSUPPORTED)?;
        progress("load");
        let reply = super::agent::direct::infer(
            &model,
            "/v1/chat/completions",
            json!({"messages":messages,"stream":true}),
            None,
        )
        .await?;
        return read_text(reply.into_body(), name.to_owned(), emit).await;
    }
    let hub = Arc::new(open(origin).await?);
    let directory = inventory_directory(None)
        .ok_or_else(|| ChatError("The model daemon runtime directory is unavailable.".into()))?;
    let Value::Object(body) = json!({ "model": model, "messages": messages, "stream": true })
    else {
        return Err(Refusal::BODY_INVALID.into());
    };
    let reply = route::submit(
        route::Source {
            pinned: None,
            hub: &hub,
            requests: &REQUESTS,
            progress: &progress,
            port: DEFAULT_PORT,
            directory: &directory,
            usage: usage::Sink::Native(Arc::clone(&hub)),
        },
        Endpoint::Chat,
        &local_headers(),
        body,
    )
    .await
    .inspect_err(|error| progress(error.code))?;
    if !reply.status().is_success() {
        return Err(ChatError(
            "The model runtime refused the chat request.".into(),
        ));
    }
    read_text(reply.into_body(), model, emit).await
}

async fn read_text(
    mut body: super::upstream::Body,
    model: String,
    mut emit: impl FnMut(String) -> bool,
) -> Result<(), ChatError> {
    let mut parser = protocol::EventLines::new(model, false);
    while let Some(frame) = body.frame().await {
        let frame =
            frame.map_err(|_| ChatError("The model reply stream was interrupted.".into()))?;
        let Ok(mut bytes) = frame.into_data() else {
            continue;
        };
        while !bytes.is_empty() {
            let Some(line) = parser
                .next(&mut bytes)
                .map_err(|_| ChatError("The model runtime sent an unreadable reply.".into()))?
            else {
                continue;
            };
            let Some(data) = line.strip_prefix(b"data:") else {
                continue;
            };
            let data = data.trim_ascii();
            if data == b"[DONE]" {
                return Ok(());
            }
            if data.is_empty() {
                continue;
            }
            let value: Value = serde_json::from_slice(data)
                .map_err(|_| ChatError("The model runtime sent an unreadable reply.".into()))?;
            if let Some(text) = value["choices"][0]["delta"]["content"].as_str()
                && !text.is_empty()
                && !emit(text.to_owned())
            {
                return Ok(());
            }
        }
    }
    Err(ChatError("The model reply ended before completion.".into()))
}
