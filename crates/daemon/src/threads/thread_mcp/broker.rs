//! Issues the credential of each thread and takes the framed calls of its tools on a private Unix
//! socket (THR-127). A call names no thread of its own: the credential says whose call it is.

use std::collections::BTreeMap;
use std::io::{self, Write as _};
use std::os::unix::fs::{DirBuilderExt as _, PermissionsExt as _};
use std::path::{Path, PathBuf};

use agent_threads::tree::{self, MOST_CALL_BYTES, TOKEN_BYTES, TreeCall};
use serde_json::Value;
use sha2::{Digest as _, Sha256};
use tokio::io::{AsyncReadExt as _, AsyncWriteExt as _};
use tokio::net::{UnixListener, UnixStream};
use tokio::sync::{mpsc, oneshot};
use tokio::task::{JoinHandle, JoinSet};
use uuid::Uuid;
use zeroize::Zeroizing;

use super::{ANSWER_TIME, Answer, FOLDER, READ_TIME, socket};

const PARALLEL: usize = 8;

type Fingerprint = [u8; TOKEN_BYTES];

struct Credential {
    actor: Uuid,
    _files: Vec<tempfile::NamedTempFile>,
}

/// The files that a program reads to reach the tools of its thread.
pub(in crate::threads) struct Issued {
    /// The credential, for the arguments of the adapter.
    pub credential: PathBuf,
}

pub(in crate::threads) struct Broker {
    folder: PathBuf,
    socket: PathBuf,
    credentials: BTreeMap<Fingerprint, Credential>,
    incoming: mpsc::Receiver<Raw>,
    task: JoinHandle<()>,
}

/// A call as the socket read it, before its credential is known.
struct Raw {
    fingerprint: Fingerprint,
    call: TreeCall,
    answer: oneshot::Sender<Answer>,
}

/// A call of the thread `actor`, which the runner answers once.
pub(in crate::threads) struct Request {
    pub actor: Uuid,
    pub call: TreeCall,
    pub answer: oneshot::Sender<Answer>,
}

impl Broker {
    pub(in crate::threads) fn bind(dir: &Path) -> io::Result<Self> {
        let folder = dir.join(FOLDER);
        fresh_folder(&folder)?;
        let socket = socket(dir);
        missing_ok(std::fs::remove_file(&socket))?;
        let listener = UnixListener::bind(&socket)?;
        std::fs::set_permissions(&socket, std::fs::Permissions::from_mode(0o600))?;
        let (send, incoming) = mpsc::channel(PARALLEL);
        Ok(Self {
            folder,
            socket,
            credentials: BTreeMap::new(),
            incoming,
            task: tokio::spawn(accept(listener, send)),
        })
    }

    /// A new credential of the thread `actor` in a file of mode 0600. With `config`, a file of
    /// the MCP configuration that names the adapter is made beside it, also of mode 0600.
    pub(in crate::threads) fn issue(
        &mut self,
        actor: Uuid,
        config: Option<&dyn Fn(&Path) -> Value>,
    ) -> io::Result<(Issued, Option<PathBuf>)> {
        let mut token = Zeroizing::new([0; TOKEN_BYTES]);
        getrandom::fill(token.as_mut()).map_err(io::Error::other)?;
        let fingerprint = Sha256::digest(token.as_slice()).into();
        let file = self.private_file("root-", token.as_slice())?;
        let credential = file.path().to_owned();
        let mut files = vec![file];
        let config = match config {
            Some(config) => {
                let text = serde_json::to_vec(&config(&credential)).map_err(io::Error::other)?;
                let made = self.private_file("config-", &text)?;
                let path = made.path().to_owned();
                files.push(made);
                Some(path)
            }
            None => None,
        };
        self.credentials.insert(
            fingerprint,
            Credential {
                actor,
                _files: files,
            },
        );
        Ok((Issued { credential }, config))
    }

    fn private_file(&self, prefix: &str, bytes: &[u8]) -> io::Result<tempfile::NamedTempFile> {
        let mut file = tempfile::Builder::new()
            .prefix(prefix)
            .tempfile_in(&self.folder)?;
        file.as_file()
            .set_permissions(std::fs::Permissions::from_mode(0o600))?;
        file.write_all(bytes)?;
        Ok(file)
    }

    pub(in crate::threads) fn revoke(&mut self, thread: Uuid) {
        self.credentials
            .retain(|_, credential| credential.actor != thread);
    }

    pub(in crate::threads) fn revoke_all(&mut self) {
        self.credentials.clear();
    }

    /// The next call of a live credential. A call of a credential that is not live is refused
    /// here, with the same words as any refusal, so that it learns nothing.
    pub(in crate::threads) async fn next(&mut self) -> Option<Request> {
        loop {
            let raw = self.incoming.recv().await?;
            match self.credentials.get(&raw.fingerprint) {
                Some(credential) => {
                    return Some(Request {
                        actor: credential.actor,
                        call: raw.call,
                        answer: raw.answer,
                    });
                }
                None => {
                    let _ = raw.answer.send(Err(super::UNAVAILABLE.to_owned()));
                }
            }
        }
    }
}

impl Drop for Broker {
    fn drop(&mut self) {
        self.revoke_all();
        self.task.abort();
        let _ = std::fs::remove_file(&self.socket);
        let _ = std::fs::remove_dir(&self.folder);
    }
}

fn fresh_folder(folder: &Path) -> io::Result<()> {
    // The runner lock excludes another legitimate owner; remove_dir_all does not follow links.
    missing_ok(std::fs::remove_dir_all(folder))?;
    std::fs::DirBuilder::new().mode(0o700).create(folder)
}

fn missing_ok(result: io::Result<()>) -> io::Result<()> {
    match result {
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
        result => result,
    }
}

async fn accept(listener: UnixListener, send: mpsc::Sender<Raw>) {
    let mut requests = JoinSet::new();
    loop {
        tokio::select! {
            _ = requests.join_next(), if !requests.is_empty() => {}
            stream = listener.accept(), if requests.len() < PARALLEL => {
                let Ok((stream, _)) = stream else { break };
                let uid = rustix::process::geteuid().as_raw();
                if stream.peer_cred().is_ok_and(|peer| peer.uid() == uid) {
                    let send = send.clone();
                    requests.spawn(async move {
                        let _ = serve(stream, send).await;
                    });
                }
            }
        }
    }
}

/// Reads one frame, its length checked before its bytes are kept, then gives the call to the
/// runner and writes its answer as a frame.
async fn serve(mut stream: UnixStream, send: mpsc::Sender<Raw>) -> io::Result<()> {
    let Ok(read) = tokio::time::timeout(READ_TIME, read_frame(&mut stream)).await else {
        return Ok(());
    };
    let Ok((token, call)) = read.and_then(|frame| {
        tree::read_call(&frame).map_err(|_| io::Error::from(io::ErrorKind::InvalidData))
    }) else {
        return Ok(());
    };
    let fingerprint = Sha256::digest(token).into();
    let (answer, answered) = oneshot::channel();
    let raw = Raw {
        fingerprint,
        call,
        answer,
    };
    if send.send(raw).await.is_err() {
        return Ok(());
    }
    let answer = tokio::time::timeout(ANSWER_TIME, answered)
        .await
        .ok()
        .and_then(Result::ok)
        .unwrap_or_else(|| Err(super::UNAVAILABLE.to_owned()));
    stream.write_all(&super::reply_frame(&answer)).await
}

async fn read_frame(stream: &mut UnixStream) -> io::Result<Zeroizing<Vec<u8>>> {
    let mut frame = Zeroizing::new(vec![0; TOKEN_BYTES + 4]);
    stream.read_exact(&mut frame).await?;
    let head: [u8; 4] = frame[TOKEN_BYTES..]
        .try_into()
        .map_err(|_| io::Error::from(io::ErrorKind::InvalidData))?;
    let length = tree::length(head, MOST_CALL_BYTES)
        .map_err(|_| io::Error::from(io::ErrorKind::InvalidData))?;
    frame.resize(TOKEN_BYTES + 4 + length, 0);
    stream.read_exact(&mut frame[TOKEN_BYTES + 4..]).await?;
    let mut extra = [0];
    if stream.read(&mut extra).await? != 0 {
        return Err(io::ErrorKind::InvalidData.into());
    }
    Ok(frame)
}
