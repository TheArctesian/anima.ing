//! The computer that shows a direct session (K4 Section 15.1): each session has a link process of its own.

use std::{
    collections::HashMap,
    path::Path,
    process::Stdio,
    sync::{Arc, Mutex, MutexGuard, PoisonError},
    time::Duration,
};

use serde::Deserialize;
use tauri::{Runtime, State, Webview};
use tokio::{
    io::{AsyncBufReadExt, AsyncWriteExt, BufReader, Lines},
    process::{Child, ChildStdin, ChildStdout, Command},
    time::timeout,
};
use zeroize::Zeroizing;

use super::{LinkError, PROGRAM, environment, folders, from_main};

const KEY_WAIT: Duration = Duration::from_secs(3);
/// How long a key waits for the address that the hub gives for it.
const ADDRESS_WAIT: Duration = Duration::from_secs(30);
/// After this time the client goes through the hub (DRS-011).
const DIRECT_WAIT: Duration = Duration::from_secs(5);
const WAITING_LIMIT: usize = 16;
const ADDRESS_LIMIT: usize = 16_000;

/// The sessions whose key the hub has, each under that key, until the client gives the address.
#[derive(Clone, Default)]
pub struct Viewers(Arc<Mutex<HashMap<String, Viewer>>>);

impl Viewers {
    fn waiting(&self) -> MutexGuard<'_, HashMap<String, Viewer>> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    async fn key(&self, program: &Path, folder: &Path) -> Result<String, LinkError> {
        let (key, viewer) = Viewer::start(program, folder).await?;
        {
            let mut waiting = self.waiting();
            if waiting.len() >= WAITING_LIMIT {
                return Err(LinkError::Busy);
            }
            waiting.insert(key.clone(), viewer);
        }
        let (viewers, unused) = (self.clone(), key.clone());
        tokio::spawn(async move {
            tokio::time::sleep(ADDRESS_WAIT).await;
            viewers.waiting().remove(&unused);
        });
        Ok(key)
    }

    async fn open(
        &self,
        key: &str,
        address: &str,
        within: Duration,
    ) -> Result<Option<u16>, LinkError> {
        let viewer = self.waiting().remove(key).ok_or(LinkError::Failed)?;
        // A program that is dropped before its time stops, so no session opens after the client went to the hub.
        timeout(within, viewer.open(address))
            .await
            .unwrap_or(Ok(None))
    }
}

/// One link process. It ends when its standard input closes, so it does not outlive the app.
struct Viewer {
    child: Child,
    stdin: ChildStdin,
    lines: Lines<BufReader<ChildStdout>>,
}

impl Viewer {
    /// `folder` is the folder of this computer's own link, which names the relay (K4 Section 15.1).
    async fn start(program: &Path, folder: &Path) -> Result<(String, Self), LinkError> {
        let mut child = Command::new(program)
            .env_clear()
            .envs(environment(|name| std::env::var_os(name)))
            .args(["session", "-state"])
            .arg(folder)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .kill_on_drop(true)
            .spawn()
            .map_err(|_| LinkError::Failed)?;
        let stdin = child.stdin.take().ok_or(LinkError::Failed)?;
        let stdout = child.stdout.take().ok_or(LinkError::Failed)?;
        let mut lines = BufReader::new(stdout).lines();
        let Ok(Ok(Some(key))) = timeout(KEY_WAIT, lines.next_line()).await else {
            return Err(LinkError::Failed);
        };
        let viewer = Self {
            child,
            stdin,
            lines,
        };
        Ok((key, viewer))
    }

    /// The loopback port of the session, or `None` when the program found no direct path.
    async fn open(mut self, address: &str) -> Result<Option<u16>, LinkError> {
        if address.is_empty() || address.len() > ADDRESS_LIMIT || address.contains(['\r', '\n']) {
            return Err(LinkError::Failed);
        }
        let line = Zeroizing::new(format!("{address}\n"));
        self.stdin
            .write_all(line.as_bytes())
            .await
            .map_err(|_| LinkError::Failed)?;
        let port = self
            .lines
            .next_line()
            .await
            .map_err(|_| LinkError::Failed)?
            .as_deref()
            .and_then(loopback_port);
        if port.is_some() {
            tokio::spawn(async move {
                let _open = self.stdin;
                let _ = self.child.wait().await;
            });
        }
        Ok(port)
    }
}

fn loopback_port(line: &str) -> Option<u16> {
    line.strip_prefix("127.0.0.1:")?
        .parse()
        .ok()
        .filter(|port| *port != 0)
}

/// The public key of one new session, for the hub (`openDirectSession`).
#[tauri::command]
pub async fn link_session_key<R: Runtime>(
    webview: Webview<R>,
    viewers: State<'_, Viewers>,
) -> Result<String, LinkError> {
    from_main(webview.label())?;
    let program = crate::carried::program(PROGRAM).ok_or(LinkError::NotCarried)?;
    viewers.key(&program, &folders()?.device).await
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Offered {
    viewer_key: String,
    /// The hub's answer for the key. It is a secret (LNK-008).
    address: Zeroizing<String>,
    within_ms: u64,
}

/// Goes to the shown device at the address of `offered`. The answer is the loopback port of the session, or `null`
/// when there is no direct path in `within_ms`, which is never more than 5 seconds.
#[tauri::command]
pub async fn link_session_open<R: Runtime>(
    webview: Webview<R>,
    viewers: State<'_, Viewers>,
    offered: Offered,
) -> Result<Option<u16>, LinkError> {
    from_main(webview.label())?;
    let within = Duration::from_millis(offered.within_ms).min(DIRECT_WAIT);
    viewers
        .open(&offered.viewer_key, &offered.address, within)
        .await
}

#[cfg(all(test, unix))]
#[path = "viewer_tests.rs"]
mod tests;
