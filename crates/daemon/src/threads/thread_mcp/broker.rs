//! Issues credentials and accepts fixed-size requests on a private Unix socket.

use std::collections::BTreeMap;
use std::io::{self, Write as _};
use std::os::unix::fs::{DirBuilderExt as _, PermissionsExt as _};
use std::path::{Path, PathBuf};

use agent_threads::control::RunState;
use serde_json::{Value, json};
use sha2::{Digest as _, Sha256};
use tokio::io::{AsyncReadExt as _, AsyncWriteExt as _};
use tokio::net::{UnixListener, UnixStream};
use tokio::sync::{mpsc, oneshot};
use tokio::task::{JoinHandle, JoinSet};
use uuid::Uuid;
use zeroize::Zeroizing;

use super::{FOLDER, REQUEST_TIME, TOKEN_BYTES, socket};

const PARALLEL: usize = 8;

type Fingerprint = [u8; TOKEN_BYTES];

struct Credential {
    actor: Uuid,
    _file: tempfile::NamedTempFile,
}

pub(in crate::threads) struct Broker {
    folder: PathBuf,
    socket: PathBuf,
    credentials: BTreeMap<Fingerprint, Credential>,
    incoming: mpsc::Receiver<Request>,
    task: JoinHandle<()>,
}

pub(in crate::threads) struct Request {
    fingerprint: Fingerprint,
    result: oneshot::Sender<Option<Value>>,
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

    pub(in crate::threads) fn issue(&mut self, actor: Uuid) -> io::Result<PathBuf> {
        let mut token = Zeroizing::new([0; TOKEN_BYTES]);
        getrandom::fill(token.as_mut()).map_err(io::Error::other)?;
        let fingerprint = Sha256::digest(token.as_slice()).into();
        let mut file = tempfile::Builder::new()
            .prefix("root-")
            .tempfile_in(&self.folder)?;
        file.as_file()
            .set_permissions(std::fs::Permissions::from_mode(0o600))?;
        file.write_all(token.as_slice())?;
        let path = file.path().to_owned();
        self.credentials
            .insert(fingerprint, Credential { actor, _file: file });
        Ok(path)
    }

    pub(in crate::threads) fn revoke(&mut self, thread: Uuid) {
        self.credentials
            .retain(|_, credential| credential.actor != thread);
    }

    pub(in crate::threads) fn revoke_all(&mut self) {
        self.credentials.clear();
    }

    pub(in crate::threads) async fn next(&mut self) -> Option<Request> {
        self.incoming.recv().await
    }

    pub(in crate::threads) fn answer(
        &self,
        request: Request,
        state: impl FnOnce(Uuid) -> Option<(RunState, Vec<(Uuid, RunState)>)>,
    ) {
        let result = self
            .credentials
            .get(&request.fingerprint)
            .and_then(|credential| {
                let actor = credential.actor;
                let (state, children) = state(actor)?;
                let children = children
                    .into_iter()
                    .map(|(id, state)| json!({ "id": id, "state": state }))
                    .collect::<Vec<_>>();
                Some(json!({ "thread": { "id": actor, "state": state }, "children": children }))
            });
        let _ = request.result.send(result);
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

async fn accept(listener: UnixListener, send: mpsc::Sender<Request>) {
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
                        let _ = tokio::time::timeout(REQUEST_TIME, serve(stream, send)).await;
                    });
                }
            }
        }
    }
}

async fn serve(mut stream: UnixStream, send: mpsc::Sender<Request>) -> io::Result<()> {
    let mut token = Zeroizing::new([0; TOKEN_BYTES]);
    stream.read_exact(token.as_mut()).await?;
    let mut extra = [0];
    if stream.read(&mut extra).await? != 0 {
        return Ok(());
    }
    let fingerprint = Sha256::digest(token.as_slice()).into();
    drop(token);
    let (result, answer) = oneshot::channel();
    if send
        .send(Request {
            fingerprint,
            result,
        })
        .await
        .is_ok()
    {
        let reply = serde_json::to_vec(&answer.await.ok().flatten())?;
        stream.write_all(&reply).await?;
    }
    Ok(())
}
