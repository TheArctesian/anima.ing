//! The node daemon receives a closed local API, never the root owner's CLI surface.
mod offers;
mod recent;

use super::{Error, Result, control};
use agent_threads::managed::{BROKER_SOCKET, LocalRequest};
use recent::Recent;
use serde_json::{Value, json};
use std::{
    os::unix::fs::PermissionsExt,
    sync::{Arc, Mutex},
    time::Duration,
};
use tokio::{
    io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader},
    net::{UnixListener, UnixStream},
    sync::Semaphore,
};

pub(super) async fn run() -> Result<()> {
    let daemon = nix::unistd::User::from_name("anima-daemon")
        .map_err(|_| Error::Refused("The enrolled daemon account is unavailable."))?
        .ok_or(Error::Refused(
            "The enrolled daemon account is unavailable.",
        ))?;
    match std::fs::remove_file(BROKER_SOCKET) {
        Ok(()) => (),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => (),
        Err(error) => return Err(error.into()),
    }
    let listener = UnixListener::bind(BROKER_SOCKET)?;
    std::fs::set_permissions(BROKER_SOCKET, std::fs::Permissions::from_mode(0o660))?;
    tokio::try_join!(
        commands(listener, daemon.uid.as_raw()),
        super::preview_broker::run(daemon.uid.as_raw()),
        super::provider_broker::run(daemon.uid.as_raw())
    )?;
    Ok(())
}

async fn commands(listener: UnixListener, uid: u32) -> Result<()> {
    let slots = Arc::new(Semaphore::new(8));
    let recent = Arc::new(Mutex::new(Recent::default()));
    loop {
        let (stream, _) = listener.accept().await?;
        if !stream.peer_cred().is_ok_and(|peer| peer.uid() == uid) {
            continue;
        }
        let Ok(slot) = Arc::clone(&slots).try_acquire_owned() else {
            continue;
        };
        let recent = Arc::clone(&recent);
        tokio::spawn(async move {
            let _slot = slot;
            let _ = tokio::time::timeout(Duration::from_secs(75), serve(stream, &recent)).await;
        });
    }
}

async fn serve(stream: UnixStream, recent: &Mutex<Recent>) -> Result<()> {
    let (reading, mut writing) = stream.into_split();
    let mut frame = Vec::new();
    tokio::time::timeout(
        Duration::from_secs(5),
        BufReader::new(reading)
            .take(65537)
            .read_until(b'\n', &mut frame),
    )
    .await
    .map_err(|_| Error::Refused("Incomplete broker request."))??;
    if frame.len() > 65536 || frame.last() != Some(&b'\n') {
        return Err(Error::Refused("Invalid broker request size."));
    }
    let request: LocalRequest = serde_json::from_slice(&frame)?;
    let reply = match answer(request, recent).await {
        Ok(value) => json!({"ok":true,"value":value}),
        Err(_) => json!({"ok":false,"error":"Managed Code broker operation did not complete."}),
    };
    let mut bytes = serde_json::to_vec(&reply)?;
    if bytes.len() > 1_100_000 {
        return Err(Error::Refused("Broker response exceeded its limit."));
    }
    bytes.push(b'\n');
    writing.write_all(&bytes).await?;
    Ok(())
}

async fn answer(request: LocalRequest, recent: &Mutex<Recent>) -> Result<Value> {
    match request {
        LocalRequest::Offers => offers::offers(false, recent)
            .await
            .and_then(|inventory| Ok(serde_json::to_value(inventory.workspaces)?)),
        LocalRequest::OffersWithServers => offers::offers(true, recent)
            .await
            .and_then(|inventory| Ok(serde_json::to_value(inventory)?)),
        LocalRequest::ClosePreview {
            endpoint,
            revision,
            principal,
        } => super::previews::close_for(endpoint, revision, principal),
        LocalRequest::Snapshot {
            workspace,
            generation,
            thread,
            principal,
            after,
        } => {
            let transcript = control::Transcript {
                workspace,
                generation,
                thread,
                principal,
            };
            control::snapshot(transcript, after).await
        }
        LocalRequest::Status {
            workspace,
            request,
            principal,
        } => control::status(workspace, request, principal).await,
        LocalRequest::Deliver {
            command,
            valid_until,
        } => deliver(*command, valid_until).await,
    }
}

async fn deliver(
    command: control::Command,
    valid_until: chrono::DateTime<chrono::Utc>,
) -> Result<Value> {
    let left = valid_until.signed_duration_since(chrono::Utc::now());
    if left <= chrono::TimeDelta::zero() || left > chrono::TimeDelta::seconds(15) {
        Err(Error::Refused(
            "Managed Code delivery authorization expired or exceeds its lifetime.",
        ))
    } else {
        let remaining = left
            .to_std()
            .map_err(|_| Error::Refused("Invalid delivery deadline."))?;
        control::authorized(command, Some(tokio::time::Instant::now() + remaining)).await
    }
}
