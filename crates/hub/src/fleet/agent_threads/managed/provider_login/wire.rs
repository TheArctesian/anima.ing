//! Provider-specific live frames; arbitrary provider output never reaches clients.
use super::{Lease, targets};
use serde::Deserialize;
use serde_json::json;
use std::time::Duration;
use tokio::io::{AsyncWriteExt, WriteHalf};
use zeroize::Zeroizing;

#[derive(Deserialize)]
#[serde(tag = "state", rename_all = "kebab-case", deny_unknown_fields)]
pub(super) enum Event {
    Challenge {
        verification_url: String,
        code: String,
    },
    PasteChallenge {
        verification_url: String,
    },
    SharedReady,
    SharedAccepted,
    AlreadySignedIn,
    Succeeded,
    Failed,
    Cancelled,
    Expired,
}

pub(super) async fn receive(reply: &mut Option<Lease>) -> Option<Zeroizing<String>> {
    match reply {
        Some(lease) => lease.receive.recv().await,
        None => std::future::pending().await,
    }
}

pub(super) async fn send(
    pipe: &mut WriteHalf<targets::Reached>,
    code: &str,
    deadline: tokio::time::Instant,
) -> std::io::Result<()> {
    let mut frame =
        Zeroizing::new(serde_json::to_vec(&json!({"code":code})).map_err(std::io::Error::other)?);
    frame.push(b'\n');
    tokio::time::timeout_at(
        deadline.min(tokio::time::Instant::now() + Duration::from_secs(5)),
        async {
            pipe.write_all(&frame).await?;
            pipe.flush().await
        },
    )
    .await
    .map_err(|_| std::io::Error::other("provider reply timed out"))?
}
