//! Bind Hosting to an enrolled HTTPS origin or the installed relay's hub.
use std::{path::Path, time::Duration};

use serde::Deserialize;
use tokio::{
    io::{AsyncBufReadExt as _, AsyncReadExt as _, AsyncWriteExt as _, BufReader},
    net::UnixStream,
    time,
};

use crate::{
    config::origin::{Origin, Reach},
    hub::link_socket,
};

const TRANSPORT: &str = "/var/lib/anima-daemon/link.sock";
const CONTROL: &str = "/var/lib/anima-link/control.sock";
const DEADLINE: Duration = Duration::from_secs(2);

const LINK_PREFIX: &str = "link:sha256:";

#[derive(Clone)]
pub(super) struct Hub {
    pub(super) wire: String,
    https_origin: Option<String>,
}

impl Hub {
    pub(super) async fn enrolled(origin: &Origin) -> Option<Self> {
        match origin.reach() {
            Reach::Https(url) => Some(Self {
                wire: format!("https://{}:443", url.host_str()?),
                https_origin: Some(origin.as_text()),
            }),
            Reach::LinkSocket(path) if path == Path::new(TRANSPORT) => Some(Self {
                wire: format!("{LINK_PREFIX}{}", fingerprint().await?),
                https_origin: None,
            }),
            Reach::LinkSocket(_) | Reach::OwnLinkSocket => None,
        }
    }

    pub(super) fn journal(&self) -> &str {
        self.https_origin.as_deref().unwrap_or(&self.wire)
    }

    pub(super) async fn current(&self) -> bool {
        match self.wire.strip_prefix(LINK_PREFIX) {
            Some(expected) => fingerprint().await.as_deref() == Some(expected),
            None => true,
        }
    }
}

async fn fingerprint() -> Option<String> {
    time::timeout(DEADLINE, read_fingerprint(Path::new(CONTROL)))
        .await
        .ok()
        .flatten()
}

async fn read_fingerprint(socket: &Path) -> Option<String> {
    link_socket::trusted(socket).ok()?;
    let mut stream = UnixStream::connect(socket).await.ok()?;
    if stream.peer_cred().ok()?.uid() != crate::config::private_file::running_user().ok()? {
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
    answer.ok.then_some(answer.result?).filter(|fingerprint| {
        fingerprint.len() == 64
            && fingerprint
                .bytes()
                .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
    })
}

#[derive(Deserialize)]
struct Answer {
    ok: bool,
    result: Option<String>,
}
