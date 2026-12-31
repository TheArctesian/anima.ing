//! Read the authenticated Hub identity from the owner socket of the link that serves this daemon.
use daemon_core::source_jobs::{LINK_ORIGIN_PREFIX, link_fingerprint};
use serde::Deserialize;
use std::{
    path::{Path, PathBuf},
    time::Duration,
};
use tokio::{
    io::{AsyncBufReadExt as _, AsyncReadExt as _, AsyncWriteExt as _, BufReader},
    net::UnixStream,
    time,
};

use crate::config::origin::{Origin, Reach};

/// The two sockets of the link of Anima OS.
const TRANSPORT: &str = "/var/lib/anima-daemon/link.sock";
const CONTROL: &str = "/var/lib/anima-link/control.sock";

/// The state folders of a link of this user, below its application data: the link of
/// `deploy/bin/anima-install`, then the link of the desktop app of each channel.
#[cfg(target_os = "macos")]
const STATES: [&str; 3] = [
    "anima-link/state",
    "ing.anima.desktop/link/device",
    "ing.anima.nightly/link/device",
];
#[cfg(target_os = "linux")]
const STATES: [&str; 3] = [
    "anima-link/state",
    "anima/link/device",
    "anima-nightly/link/device",
];
const DEADLINE: Duration = Duration::from_secs(2);

#[derive(Clone)]
pub(crate) struct LinkIdentity {
    origin: String,
    control: PathBuf,
}

impl LinkIdentity {
    pub(crate) async fn observe(origin: &Origin) -> Option<Self> {
        let Reach::LinkSocket(socket) = origin.reach() else {
            return None;
        };
        if socket == Path::new(TRANSPORT) {
            let (fingerprint, _) = observation(Path::new(CONTROL)).await?;
            return Self::of(&fingerprint, Path::new(CONTROL));
        }
        Self::serving(socket, &application_data()?).await
    }

    /// The identity of the link below `data` that listens at `transport`: a computer can have the
    /// link of more than one channel, and only the process tells which one serves this daemon.
    async fn serving(transport: &Path, data: &Path) -> Option<Self> {
        super::link_socket::trusted(transport).ok()?;
        let peer = UnixStream::connect(transport)
            .await
            .ok()?
            .peer_cred()
            .ok()?;
        for state in STATES {
            let control = data.join(state).join("control.sock");
            if let Some((fingerprint, owner)) = observation(&control).await
                && Some(owner) == peer.pid()
            {
                return Self::of(&fingerprint, &control);
            }
        }
        None
    }

    fn of(fingerprint: &str, control: &Path) -> Option<Self> {
        let origin = format!("{LINK_ORIGIN_PREFIX}{fingerprint}");
        link_fingerprint(&origin).is_some().then(|| Self {
            origin,
            control: control.to_owned(),
        })
    }

    /// The identity that the link of Anima OS had when a file kept it.
    #[cfg(target_os = "linux")]
    pub(crate) fn parse(origin: &str) -> Option<Self> {
        Self::of(link_fingerprint(origin)?, Path::new(CONTROL))
    }

    pub(crate) fn origin(&self) -> &str {
        &self.origin
    }

    pub(crate) async fn current(&self) -> bool {
        observation(&self.control)
            .await
            .is_some_and(|(observed, _)| Some(observed.as_str()) == link_fingerprint(&self.origin))
    }

    /// Whether `process`, the peer of a connection to the transport socket, is the link that
    /// holds this identity now.
    #[cfg(target_os = "linux")]
    pub(super) async fn admits(&self, process: Option<i32>) -> bool {
        let Some(pid) = process else {
            return false;
        };
        observation(&self.control)
            .await
            .is_some_and(|(observed, owner)| {
                owner == pid && Some(observed.as_str()) == link_fingerprint(&self.origin)
            })
    }
}

/// The folder of the application data of this user, as the link and the desktop app name it.
fn application_data() -> Option<PathBuf> {
    let home = std::env::var_os("HOME")
        .map(PathBuf::from)
        .filter(|home| home.is_absolute());
    #[cfg(target_os = "macos")]
    return Some(home?.join("Library/Application Support"));
    #[cfg(target_os = "linux")]
    std::env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .filter(|data| data.is_absolute())
        .or_else(|| Some(home?.join(".local/share")))
}

async fn observation(control: &Path) -> Option<(String, i32)> {
    time::timeout(DEADLINE, read_fingerprint(control))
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

#[cfg(test)]
mod tests {
    use std::os::unix::fs::DirBuilderExt as _;

    use tokio::net::UnixListener;

    use super::*;

    fn private(folder: &Path) {
        std::fs::DirBuilder::new()
            .recursive(true)
            .mode(0o700)
            .create(folder)
            .unwrap();
    }

    fn answer(control: UnixListener, key: &'static str) {
        tokio::spawn(async move {
            while let Ok((mut stream, _)) = control.accept().await {
                let mut request = String::new();
                BufReader::new(&mut stream)
                    .read_line(&mut request)
                    .await
                    .unwrap();
                assert_eq!(request.trim(), r#"{"verb":"hub.fingerprint"}"#);
                let reply = format!("{{\"ok\":true,\"result\":\"{}\"}}\n", key.repeat(64));
                stream.write_all(reply.as_bytes()).await.unwrap();
            }
        });
    }

    #[tokio::test]
    async fn h62_the_link_of_an_ordinary_computer_names_its_hub() {
        // Not the default folder: a Mac refuses the path of a socket that is longer than 103 bytes.
        let data = tempfile::Builder::new().tempdir_in("/tmp").unwrap();
        let data = data.path().canonicalize().unwrap();
        let transport = data.join("daemon/link.sock");
        private(transport.parent().unwrap());
        assert!(LinkIdentity::serving(&transport, &data).await.is_none());
        let _daemon = UnixListener::bind(&transport).unwrap();
        assert!(
            LinkIdentity::serving(&transport, &data).await.is_none(),
            "no link of this user says which hub it reaches"
        );

        let state = data.join(STATES[2]);
        private(&state);
        answer(UnixListener::bind(state.join("control.sock")).unwrap(), "a");
        let link = LinkIdentity::serving(&transport, &data).await.unwrap();
        assert_eq!(link.origin(), format!("link:sha256:{}", "a".repeat(64)));
        assert!(link.current().await);

        std::fs::remove_file(state.join("control.sock")).unwrap();
        answer(UnixListener::bind(state.join("control.sock")).unwrap(), "b");
        assert!(!link.current().await, "the link reaches a different hub");
    }
}
