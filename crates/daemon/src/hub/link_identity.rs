//! Read the authenticated Hub identity from the installed relay's owner socket.
use daemon_core::source_jobs::{LINK_ORIGIN_PREFIX, link_fingerprint};
use serde::Deserialize;
use std::{path::Path, time::Duration};
use tokio::{
    io::{AsyncBufReadExt as _, AsyncReadExt as _, AsyncWriteExt as _, BufReader},
    net::UnixStream,
    time,
};

use crate::config::origin::{Origin, Reach};

const TRANSPORT: &str = "/var/lib/anima-daemon/link.sock";
const CONTROL: &str = "/var/lib/anima-link/control.sock";
const DEADLINE: Duration = Duration::from_secs(2);

#[derive(Clone)]
pub(crate) struct LinkIdentity(String);

impl LinkIdentity {
    pub(crate) async fn observe(origin: &Origin) -> Option<Self> {
        let Reach::LinkSocket(socket) = origin.reach() else {
            return None;
        };
        if socket != Path::new(TRANSPORT) {
            return None;
        }
        Self::parse(format!("{LINK_ORIGIN_PREFIX}{}", fingerprint().await?))
    }

    pub(crate) fn parse(origin: String) -> Option<Self> {
        link_fingerprint(&origin).is_some().then_some(Self(origin))
    }

    pub(crate) fn origin(&self) -> &str {
        &self.0
    }

    pub(crate) async fn current(&self) -> bool {
        fingerprint().await.as_deref() == link_fingerprint(&self.0)
    }

    /// Whether `process`, the peer of a connection to the transport socket, is the link that
    /// holds this identity now.
    pub(super) async fn admits(&self, process: Option<i32>) -> bool {
        let Some(pid) = process else {
            return false;
        };
        observation().await.is_some_and(|(observed, owner)| {
            owner == pid && Some(observed.as_str()) == link_fingerprint(&self.0)
        })
    }
}

async fn fingerprint() -> Option<String> {
    observation().await.map(|(value, _)| value)
}

async fn observation() -> Option<(String, i32)> {
    time::timeout(DEADLINE, read_fingerprint(Path::new(CONTROL)))
        .await
        .ok()
        .flatten()
}

async fn read_fingerprint(socket: &Path) -> Option<(String, i32)> {
    super::link_socket::trusted(socket).ok()?;
    let mut stream = UnixStream::connect(socket).await.ok()?;
    let peer = stream.peer_cred().ok()?;
    if peer.uid() != crate::config::private_file::running_user().ok()? {
        return None;
    }
    stream
        .write_all(b"{\"verb\":\"hub.fingerprint\"}\n")
        .await
        .ok()?;
    let mut response = Vec::new();
    BufReader::new(stream)
        .take(256)
        .read_until(b'\n', &mut response)
        .await
        .ok()?;
    let answer: Answer = serde_json::from_slice(response.strip_suffix(b"\n")?).ok()?;
    answer.ok.then_some((answer.result?, peer.pid()?))
}

#[derive(Deserialize)]
struct Answer {
    ok: bool,
    result: Option<String>,
}
