//! Operator-local bridge to one enrollment attempt on the already enrolled daemon.

mod local;

use std::{io, time::Duration};

use chrono::{DateTime, Utc};
use daemon_core::phone_selection::{HubReply, OFFER_SECONDS};
use serde::{Deserialize, Serialize};
use tokio::{
    io::AsyncReadExt as _,
    net::UnixStream,
    time::{Instant, timeout_at},
};
use uuid::Uuid;
use zeroize::Zeroizing;

use super::HubTarget;
use crate::{
    config::{home::Home, origin::Reach, private_file},
    device_leases::android_phone::{AndroidSelection, PhoneError},
    token_store::Credential,
};

const TOTAL: Duration = Duration::from_secs(OFFER_SECONDS + 18);

#[derive(Serialize, Deserialize)]
#[serde(tag = "state", rename_all = "snake_case", deny_unknown_fields)]
enum LocalReply {
    Ready {
        node: Uuid,
        selection: Uuid,
        expires_at: DateTime<Utc>,
    },
    Done {
        enrolled: bool,
    },
    Unavailable,
}

pub(super) async fn run(home: Home, target: HubTarget) {
    if target.device.is_nil() || matches!(target.origin.reach(), Reach::OwnLinkSocket) {
        return;
    }
    let Ok(uid) = private_file::running_user() else {
        return;
    };
    if uid == 0 {
        return;
    }
    let Ok(binding) = local::SelectionListener::bind(&home) else {
        return;
    };
    while let Ok((mut peer, _)) = binding.listener.accept().await {
        if !local::same_user(&peer, uid) {
            continue;
        }
        // One local selection occupies this node at a time. The original deadline includes
        // admission, the operator's confirmation, and the post-confirmation safety probe.
        let until = Instant::now() + TOTAL;
        if !matches!(
            timeout_at(until, serve(&mut peer, &home, &target)).await,
            Ok(Ok(()))
        ) {
            let _ = tokio::time::timeout(
                Duration::from_millis(250),
                local::write(&mut peer, &LocalReply::Unavailable),
            )
            .await;
        }
    }
}

async fn serve(peer: &mut UnixStream, home: &Home, target: &HubTarget) -> Result<(), PhoneError> {
    let raw = tokio::time::timeout(Duration::from_secs(1), local::read(peer, 97))
        .await
        .map_err(|_| PhoneError::Serial)?
        .map_err(|_| PhoneError::Serial)?;
    let serial = std::str::from_utf8(&raw).map_err(|_| PhoneError::Serial)?;
    let (mut incoming, mut outgoing) = peer.split();
    tokio::select! {
        result = exchange(&mut outgoing, home, target, Zeroizing::new(serial.to_owned())) => result,
        _ = incoming.read_u8() => Err(PhoneError::Exchange),
    }
}

async fn exchange(
    out: &mut tokio::net::unix::WriteHalf<'_>,
    home: &Home,
    target: &HubTarget,
    serial: Zeroizing<String>,
) -> Result<(), PhoneError> {
    let stored = enrolled_credential(home.clone(), target.clone()).await?;
    let selection = AndroidSelection::prepare(serial, home.dir(), target.device).await?;
    let offered = selection.offer();
    let mut socket = target.hub.open_phone_selection(&stored.token).await?;
    let until = Instant::now() + Duration::from_secs(OFFER_SECONDS);
    timeout_at(until, async {
        socket.send(&offered).await?;
        let HubReply::Ready { expires_at } = socket.receive().await? else {
            return Err(PhoneError::Exchange);
        };
        local::write(
            out,
            &LocalReply::Ready {
                node: target.device,
                selection: offered.selection,
                expires_at,
            },
        )
        .await
        .map_err(|_| PhoneError::Exchange)?;
        let rechecked = selection.recheck(socket.receive().await?).await?;
        socket.send(&rechecked).await?;
        let HubReply::Done { enrolled } = socket.receive().await? else {
            return Err(PhoneError::Exchange);
        };
        local::write(
            out,
            &LocalReply::Done {
                enrolled: enrolled && rechecked.eligible,
            },
        )
        .await
        .map_err(|_| PhoneError::Exchange)
    })
    .await
    .map_err(|_| PhoneError::Exchange)?
}

async fn enrolled_credential(home: Home, target: HubTarget) -> Result<Credential, PhoneError> {
    tokio::task::spawn_blocking(move || {
        let config = home.read_config().ok()??;
        if config.device != target.device || config.hub != target.origin {
            return None;
        }
        target
            .tokens
            .remote_credential(&config)
            .ok()?
            .filter(|credential| credential.hub == config.hub && credential.expires_at > Utc::now())
    })
    .await
    .map_err(|_| PhoneError::Exchange)?
    .ok_or(PhoneError::Exchange)
}

/// Offers one explicitly supplied USB serial to the already-running local daemon.
///
/// Returns true only when the hub confirms that the operator enrolled the phone.
///
/// # Errors
/// The daemon or hub is unavailable, the selection expired, or the device could not be verified.
pub async fn select_android_test_phone(home: &Home, serial: &str) -> io::Result<bool> {
    let mut peer = local::client(home).await?;
    let mut request = Zeroizing::new(serial.as_bytes().to_vec());
    request.push(b'\n');
    let until = Instant::now() + TOTAL;
    timeout_at(until, async {
        use tokio::io::AsyncWriteExt as _;
        peer.write_all(&request).await?;
        let Some(LocalReply::Ready {
            node,
            selection,
            expires_at,
        }) = read_reply(&mut peer).await?
        else {
            return Err(local::unavailable());
        };
        println!("On this node, this selection expires at {expires_at}.");
        println!("After reviewing the test-phone notice, enroll it with:");
        println!(
            "anima device test-phone enroll --node {node} --selection {selection} --request-id {}",
            Uuid::now_v7()
        );
        match read_reply(&mut peer).await? {
            Some(LocalReply::Done { enrolled }) => Ok(enrolled),
            _ => Err(local::unavailable()),
        }
    })
    .await
    .map_err(|_| local::unavailable())?
}

async fn read_reply(peer: &mut UnixStream) -> io::Result<Option<LocalReply>> {
    Ok(serde_json::from_slice(&local::read(peer, 512).await?).ok())
}
