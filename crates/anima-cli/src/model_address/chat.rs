//! Narrow native chat entry points. The web view gets neither the model key nor the hub credential.

use std::sync::Arc;

use base64::{Engine as _, engine::general_purpose::STANDARD};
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
    System,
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
    send_with_progress(
        (origin, model, messages),
        ChatOptions::default(),
        emit,
        |_| {},
    )
    .await
}

#[derive(Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct ChatOptions {
    temperature: Option<f64>,
    images: Vec<String>,
}

impl ChatOptions {
    /// The attached images, for a model that this crate does not call.
    ///
    /// # Errors
    /// An image is not an inline picture, or they are too many or too large.
    pub fn into_images(self) -> Result<Vec<String>, ChatError> {
        let size = self.images.iter().map(String::len).sum::<usize>();
        if self.images.len() > 20
            || size > INPUT_LIMIT
            || !self.images.iter().all(|url| inline_image(url))
        {
            return Err(Refusal::BODY_INVALID.into());
        }
        Ok(self.images)
    }
}

fn inline_image(url: &str) -> bool {
    let Some((mime, data)) = url.split_once(";base64,") else {
        return false;
    };
    if !matches!(
        mime,
        "data:image/png" | "data:image/jpeg" | "data:image/webp" | "data:image/gif"
    ) || data.is_empty()
        || data.len() > (10_usize << 20).div_ceil(3) * 4
    {
        return false;
    }
    STANDARD
        .decode(data)
        .is_ok_and(|bytes| bytes.len() <= 10 << 20)
}

fn request_messages(messages: &[ChatMessage], images: Vec<String>) -> Result<Value, Refusal> {
    let size = messages
        .iter()
        .map(|message| message.content.len())
        .sum::<usize>()
        + images.iter().map(String::len).sum::<usize>();
    if messages.is_empty() || images.len() > 20 || size > INPUT_LIMIT {
        return Err(Refusal::BODY_INVALID);
    }
    if images.is_empty() {
        return Ok(json!(messages));
    }
    if !matches!(messages.last().map(|m| m.role), Some(ChatRole::User))
        || !images.iter().all(|url| inline_image(url))
    {
        return Err(Refusal::BODY_INVALID);
    }
    let mut wire = json!(messages);
    let last = &mut wire[messages.len() - 1]["content"];
    let mut parts = vec![json!({"type":"text", "text": last.take()})];
    parts.extend(
        images
            .into_iter()
            .map(|url| json!({"type":"image_url","image_url":{"url":url}})),
    );
    *last = Value::Array(parts);
    Ok(wire)
}

fn request_body(messages: &[ChatMessage], options: ChatOptions) -> Result<Value, Refusal> {
    for (index, message) in messages.iter().enumerate() {
        if matches!(message.role, ChatRole::System)
            && (index != 0
                || messages.len() == 1
                || message.content.trim().is_empty()
                || message.content.encode_utf16().count() > 8192)
        {
            return Err(Refusal::BODY_INVALID);
        }
    }
    let messages = request_messages(messages, options.images)?;
    let mut body = json!({"messages":messages,"stream":true});
    if let Some(temperature) = options.temperature {
        if !(0.0..=2.0).contains(&temperature) {
            return Err(Refusal::BODY_INVALID);
        }
        body["temperature"] = json!(temperature);
    }
    Ok(body)
}

/// Deliver bounded status codes independently of generated text.
///
/// # Errors
/// Returns the same error as [`send`].
pub async fn send_with_progress(
    (origin, model, messages): (Origin, String, Vec<ChatMessage>),
    options: ChatOptions,
    emit: impl FnMut(String) -> bool,
    progress: impl Fn(&'static str) + Sync,
) -> Result<(), ChatError> {
    let body = request_body(&messages, options)?;
    if super::agent::direct::reserved(&model) {
        let (_, name) = super::agent::direct::target(&model).ok_or(Refusal::UNSUPPORTED)?;
        progress("load");
        let reply = super::agent::direct::infer(&model, "/v1/chat/completions", body, None).await?;
        return read_text(reply.into_body(), name.to_owned(), emit).await;
    }
    let hub = Arc::new(open(origin).await?);
    let directory = inventory_directory(None)
        .ok_or_else(|| ChatError("The model daemon runtime directory is unavailable.".into()))?;
    let Value::Object(mut body) = body else {
        return Err(Refusal::BODY_INVALID.into());
    };
    body.insert("model".into(), json!(model));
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn settings_are_optional_and_bounded() -> Result<(), ChatError> {
        let user = || ChatMessage {
            role: ChatRole::User,
            content: "hello".into(),
        };
        let system = || ChatMessage {
            role: ChatRole::System,
            content: "brief".into(),
        };
        let custom = |t| ChatOptions {
            temperature: Some(t),
            ..ChatOptions::default()
        };
        let default = request_body(&[user()], ChatOptions::default())?;
        assert!(default.get("temperature").is_none());
        let body = request_body(&[system(), user()], custom(0.0))?;
        assert_eq!(body["temperature"], 0.0);
        assert_eq!(body["messages"][0]["role"], "system");
        assert!(request_body(&[user(), system()], custom(1.0)).is_err());
        for t in [-0.1, 2.1, f64::NAN] {
            assert!(request_body(&[user()], custom(t)).is_err());
        }
        Ok(())
    }

    #[test]
    fn images_are_inline_only_and_reach_the_last_prompt() -> Result<(), ChatError> {
        let prompt = || ChatMessage {
            role: ChatRole::User,
            content: "describe".into(),
        };
        let url = "data:image/png;base64,iVBORw0KGgo=";
        let request = request_messages(&[prompt(), prompt()], vec![url.into()])?;
        assert_eq!(request[0]["content"], "describe");
        assert_eq!(request[1]["content"][0]["text"], "describe");
        assert_eq!(request[1]["content"][1]["image_url"]["url"], url);
        for invalid in [
            "https://example.org/photo.png",
            "file:///x",
            "data:image/svg+xml;base64,AA==",
            "data:image/png;base64,?",
        ] {
            assert!(request_messages(&[prompt()], vec![invalid.into()]).is_err());
        }
        Ok(())
    }
}
