//! One recording to the speech model of this computer, and its words back (contracts/compute/voice-models.md, Section 6.1).
//! Nothing here writes the audio, the words or the key to a file or a log (VOC-005, LOG-007).

use std::path::Path;
use std::time::Duration;

use bytes::Bytes;
use http_body_util::{BodyExt as _, Full, Limited};
use hyper::header::{AUTHORIZATION, CONTENT_TYPE, HOST, HeaderValue};
use hyper::{Request, StatusCode};
use hyper_util::rt::TokioIo;
use serde::Deserialize;
use tokio::net::TcpStream;
use tokio::time::timeout;
use zeroize::Zeroizing;

use super::super::inventory::speech::{self, NotReady};
use super::super::peer;

const CONNECT_WAIT: Duration = Duration::from_secs(5);
const MAX_REPLY: usize = 1 << 20;

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum HearError {
    #[error("{0}")]
    NotReady(#[from] NotReady),
    #[error("the recording holds no sound")]
    Empty,
    #[error("the recording is too long for the speech model")]
    TooLong,
    /// It did not answer, or a different program listens at its address.
    #[error("the speech model did not answer")]
    NoAnswer,
    #[error("the speech model failed")]
    Failed,
}

#[derive(Deserialize)]
struct Words {
    text: Zeroizing<String>,
}

/// The state of the speech model, with no request to it.
///
/// # Errors
/// [`NotReady`] with the reason.
pub fn ready(folder: &Path) -> Result<(), NotReady> {
    speech::read(folder).map(drop)
}

/// Gives the words in `samples` (16 bits, least significant byte first, one channel, 16,000 each second). Dropping the
/// future closes the connection, and the model then stops its work.
///
/// # Errors
/// [`HearError`]; it holds no words.
pub async fn hear(
    folder: &Path,
    samples: Zeroizing<Vec<u8>>,
) -> Result<Zeroizing<String>, HearError> {
    if samples.is_empty() {
        return Err(HearError::Empty);
    }
    let server = speech::read(folder)?;
    let address = (std::net::Ipv4Addr::LOCALHOST, server.port);
    let stream = timeout(CONNECT_WAIT, TcpStream::connect(address))
        .await
        .map_err(|_| HearError::NoAnswer)?
        .map_err(|_| HearError::NoAnswer)?;
    if !peer::runtime(&stream, &server.tree).await {
        return Err(HearError::NoAnswer);
    }
    let (mut sender, connection) = hyper::client::conn::http1::handshake(TokioIo::new(stream))
        .await
        .map_err(|_| HearError::NoAnswer)?;
    let mut key = Zeroizing::new(b"Bearer ".to_vec());
    key.extend_from_slice(server.key.as_bytes());
    let mut key =
        HeaderValue::from_maybe_shared(Bytes::from_owner(key)).map_err(|_| HearError::NoAnswer)?;
    key.set_sensitive(true);
    let request = Request::post("/anima/v1/speech")
        .header(HOST, format!("127.0.0.1:{}", server.port))
        .header(AUTHORIZATION, key)
        .header(CONTENT_TYPE, "application/octet-stream")
        .body(Full::new(Bytes::from_owner(samples)))
        .map_err(|_| HearError::NoAnswer)?;
    let answer = async {
        let reply = sender
            .send_request(request)
            .await
            .map_err(|_| HearError::NoAnswer)?;
        words(reply).await
    };
    // The connection lives in this future, so a stop of the person ends it too.
    tokio::pin!(connection);
    tokio::pin!(answer);
    tokio::select! {
        answer = &mut answer => answer,
        _ = &mut connection => answer.await,
    }
}

async fn words(
    reply: hyper::Response<hyper::body::Incoming>,
) -> Result<Zeroizing<String>, HearError> {
    match reply.status() {
        StatusCode::OK => {}
        StatusCode::PAYLOAD_TOO_LARGE => return Err(HearError::TooLong),
        StatusCode::BAD_REQUEST => return Err(HearError::Empty),
        _ => return Err(HearError::Failed),
    }
    let body = Limited::new(reply.into_body(), MAX_REPLY)
        .collect()
        .await
        .map_err(|_| HearError::NoAnswer)?
        .to_bytes();
    serde_json::from_slice::<Words>(&body)
        .map(|words| words.text)
        .map_err(|_| HearError::Failed)
}

#[cfg(all(test, target_os = "macos"))]
mod tests;
