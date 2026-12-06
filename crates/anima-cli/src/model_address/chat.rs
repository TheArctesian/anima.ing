//! Narrow native chat entry points. The web view gets neither the model key nor the hub credential.

use std::sync::Arc;

use http_body_util::BodyExt as _;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::hub::Origin;

use super::command::{inventory_directory, registered_hub};
use super::policy::{Endpoint, Refusal};
use super::route;
use super::{hub, protocol, usage};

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
#[error("{detail}")]
pub struct ChatError {
    code: &'static str,
    detail: String,
}

impl ChatError {
    fn new(code: &'static str, detail: impl Into<String>) -> Self {
        Self {
            code,
            detail: detail.into(),
        }
    }

    #[must_use]
    pub const fn code(&self) -> &'static str {
        self.code
    }
}

impl From<Refusal> for ChatError {
    fn from(value: Refusal) -> Self {
        Self::new(value.code, value.message)
    }
}

async fn open(origin: Origin) -> Result<crate::hub::Hub, ChatError> {
    tokio::task::spawn_blocking(move || registered_hub(origin))
        .await
        .map_err(|_| {
            ChatError::new(
                "model_address_setup",
                "The model-address credential could not be read.",
            )
        })?
        .map_err(|error| ChatError::new("model_address_setup", error.to_string()))
}

/// Lists the models the dedicated device credential can serve.
///
/// # Errors
/// The service or its credential is unavailable.
pub async fn models(origin: Origin) -> Result<Value, ChatError> {
    Ok(json!({ "data": hub::models(&open(origin).await?).await? }))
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
    if messages.is_empty()
        || messages
            .iter()
            .map(|message| message.content.len())
            .sum::<usize>()
            > INPUT_LIMIT
    {
        return Err(Refusal::BODY_INVALID.into());
    }
    let hub = Arc::new(open(origin).await?);
    let directory = inventory_directory(None).ok_or_else(|| {
        ChatError::new(
            "runtime_unavailable",
            "The model daemon runtime directory is unavailable.",
        )
    })?;
    let Value::Object(body) = json!({ "model": model, "messages": messages, "stream": true })
    else {
        return Err(Refusal::BODY_INVALID.into());
    };
    let reply = route::submit(
        route::Source {
            hub: &hub,
            port: DEFAULT_PORT,
            directory: &directory,
            usage: usage::Sink::Native(Arc::clone(&hub)),
        },
        Endpoint::Chat,
        &hyper::HeaderMap::new(),
        body,
    )
    .await?;
    if !reply.status().is_success() {
        return Err(ChatError::new(
            "runtime_refused",
            "The model runtime refused the chat request.",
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
        let frame = frame.map_err(|_| {
            ChatError::new(
                "reply_interrupted",
                "The model reply stream was interrupted.",
            )
        })?;
        let Ok(mut bytes) = frame.into_data() else {
            continue;
        };
        while !bytes.is_empty() {
            let Some(line) = parser.next(&mut bytes).map_err(|_| unreadable_reply())? else {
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
            let value: Value = serde_json::from_slice(data).map_err(|_| unreadable_reply())?;
            if let Some(text) = value["choices"][0]["delta"]["content"].as_str()
                && !text.is_empty()
                && !emit(text.to_owned())
            {
                return Ok(());
            }
        }
    }
    Err(ChatError::new(
        "reply_interrupted",
        "The model reply ended before completion.",
    ))
}

fn unreadable_reply() -> ChatError {
    ChatError::new(
        "reply_interrupted",
        "The model runtime sent an unreadable reply.",
    )
}
