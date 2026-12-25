//! `POST /anima/v1/speech` on `127.0.0.1` (Section 6.1). It says nothing about a request anywhere but in the answer.

use std::net::Ipv4Addr;
use std::sync::{Arc, Mutex, PoisonError};

use axum::Router;
use axum::body::Body;
use axum::extract::{Request, State};
use axum::http::{StatusCode, header};
use axum::response::{IntoResponse as _, Response};
use axum::routing::post;
use http_body_util::BodyExt as _;
use serde_json::json;
use subtle::ConstantTimeEq as _;
use zeroize::Zeroizing;

use crate::recognizer::Hears;

pub const PATH: &str = "/anima/v1/speech";
/// The body limit of the model address: approximately 17 minutes.
const MAX_BYTES: usize = 32 << 20;

struct Speech<H> {
    key: Zeroizing<String>,
    recognizer: Arc<Mutex<H>>,
    /// One recording at a time. A person who stops leaves this line, so nothing hears that recording.
    turn: tokio::sync::Mutex<()>,
}

/// An error of the contract; it holds no words.
enum Refused {
    AudioInvalid,
    KeyWrong,
    TooLarge,
    SpeechFailed,
}

impl Refused {
    fn answer(&self) -> Response {
        let (status, code) = match self {
            Self::AudioInvalid => (StatusCode::BAD_REQUEST, "audio_invalid"),
            Self::KeyWrong => (StatusCode::UNAUTHORIZED, "key_wrong"),
            Self::TooLarge => (StatusCode::PAYLOAD_TOO_LARGE, "too_large"),
            Self::SpeechFailed => (StatusCode::INTERNAL_SERVER_ERROR, "speech_failed"),
        };
        (status, axum::Json(json!({ "error": { "code": code } }))).into_response()
    }
}

impl<H: Hears> Speech<H> {
    fn permits(&self, request: &Request) -> bool {
        request
            .headers()
            .get(header::AUTHORIZATION)
            .and_then(|value| value.as_bytes().strip_prefix(b"Bearer "))
            .is_some_and(|key| key.ct_eq(self.key.as_bytes()).into())
    }

    async fn hear(&self, request: Request) -> Result<Zeroizing<String>, Refused> {
        // The key comes first, so a program without it cannot fill the memory.
        if !self.permits(&request) {
            return Err(Refused::KeyWrong);
        }
        let samples = samples(&audio(request.into_body()).await?)?;
        let _turn = self.turn.lock().await;
        let recognizer = Arc::clone(&self.recognizer);
        tokio::task::spawn_blocking(move || {
            let mut recognizer = recognizer.lock().unwrap_or_else(PoisonError::into_inner);
            recognizer.hear(&samples)
        })
        .await
        .ok()
        .and_then(Result::ok)
        .ok_or(Refused::SpeechFailed)
    }
}

async fn audio(mut body: Body) -> Result<Zeroizing<Vec<u8>>, Refused> {
    let mut audio = Zeroizing::new(Vec::new());
    while let Some(frame) = body.frame().await {
        let frame = frame.map_err(|_| Refused::AudioInvalid)?;
        let Ok(part) = frame.into_data() else {
            continue;
        };
        let length = audio.len() + part.len();
        if length > MAX_BYTES {
            return Err(Refused::TooLarge);
        }
        if length > audio.capacity() {
            // A growing list leaves its old memory as it is, so the old one is a list that clears itself.
            let mut larger = Zeroizing::new(Vec::with_capacity(length.max(2 * audio.capacity())));
            larger.extend_from_slice(&audio);
            audio = larger;
        }
        audio.extend_from_slice(&part);
    }
    Ok(audio)
}

fn samples(audio: &[u8]) -> Result<Zeroizing<Vec<f32>>, Refused> {
    let (pairs, rest) = audio.as_chunks::<2>();
    if pairs.is_empty() || !rest.is_empty() {
        return Err(Refused::AudioInvalid);
    }
    let sample = |pair: &[u8; 2]| f32::from(i16::from_le_bytes(*pair)) / 32768.0;
    Ok(Zeroizing::new(pairs.iter().map(sample).collect()))
}

async fn answer<H: Hears>(State(speech): State<Arc<Speech<H>>>, request: Request) -> Response {
    match speech.hear(request).await {
        Ok(text) => axum::Json(json!({ "text": text.as_str() })).into_response(),
        Err(refused) => refused.answer(),
    }
}

pub fn routes<H: Hears>(key: Zeroizing<String>, recognizer: H) -> Router {
    let speech = Speech {
        key,
        recognizer: Arc::new(Mutex::new(recognizer)),
        turn: tokio::sync::Mutex::new(()),
    };
    Router::new()
        .route(PATH, post(answer::<H>))
        .with_state(Arc::new(speech))
}

/// Serves until `ended`, then lets the requests that run end.
///
/// # Errors
/// An I/O error of the port.
pub async fn serve<H: Hears>(
    port: u16,
    key: Zeroizing<String>,
    recognizer: H,
    ended: impl Future<Output = ()> + Send + 'static,
) -> std::io::Result<()> {
    let listener = tokio::net::TcpListener::bind((Ipv4Addr::LOCALHOST, port)).await?;
    axum::serve(listener, routes(key, recognizer))
        .with_graceful_shutdown(ended)
        .await
}

#[cfg(test)]
mod tests;
