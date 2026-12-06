//! Same-user Unix peer framing with no listening network port.

use std::{fs::File, io, path::PathBuf, time::Duration};

use rustix::fs::{FlockOperation, Mode, OFlags, flock, open};
use serde::Serialize;
use tokio::{
    io::{AsyncBufReadExt as _, AsyncReadExt as _, AsyncWrite, AsyncWriteExt as _, BufReader},
    net::{UnixListener, UnixStream},
};
use zeroize::Zeroizing;

use crate::config::{home::Home, private_file};

const SOCKET: &str = "test-phone.sock";
const LOCK: &str = "test-phone.lock";

pub(super) struct SelectionListener {
    pub(super) listener: UnixListener,
    path: PathBuf,
    _lock: File,
}

impl SelectionListener {
    pub(super) fn bind(home: &Home) -> io::Result<Self> {
        if !private_file::folder_private(home.dir())? {
            return Err(unavailable());
        }
        let lock = open(
            home.dir().join(LOCK),
            OFlags::RDWR | OFlags::CREATE | OFlags::NOFOLLOW | OFlags::CLOEXEC,
            Mode::RUSR | Mode::WUSR,
        )
        .map(File::from)?;
        flock(&lock, FlockOperation::NonBlockingLockExclusive)?;
        let path = home.dir().join(SOCKET);
        match std::fs::remove_file(&path) {
            Ok(()) => {}
            Err(error) if error.kind() == io::ErrorKind::NotFound => {}
            Err(error) => return Err(error),
        }
        let listener = UnixListener::bind(&path)?;
        Ok(Self {
            listener,
            path,
            _lock: lock,
        })
    }
}

impl Drop for SelectionListener {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.path);
    }
}

pub(super) async fn client(home: &Home) -> io::Result<UnixStream> {
    if !private_file::folder_private(home.dir())? {
        return Err(unavailable());
    }
    let path = home.dir().join(SOCKET);
    let peer = tokio::time::timeout(Duration::from_secs(2), UnixStream::connect(path))
        .await
        .map_err(|_| unavailable())?
        .map_err(|_| unavailable())?;
    if !same_user(&peer, private_file::running_user()?) {
        return Err(unavailable());
    }
    Ok(peer)
}

pub(super) fn same_user(peer: &UnixStream, uid: u32) -> bool {
    peer.peer_cred()
        .is_ok_and(|credentials| credentials.uid() == uid)
}

pub(super) async fn read(peer: &mut UnixStream, limit: usize) -> io::Result<Zeroizing<Vec<u8>>> {
    let mut line = Zeroizing::new(Vec::with_capacity(limit + 1));
    BufReader::with_capacity(1, peer)
        .take((limit + 1) as u64)
        .read_until(b'\n', &mut line)
        .await?;
    if line.len() > limit || line.pop() != Some(b'\n') {
        return Err(unavailable());
    }
    Ok(line)
}

pub(super) async fn write(
    peer: &mut (impl AsyncWrite + Unpin),
    reply: &impl Serialize,
) -> io::Result<()> {
    let mut bytes = serde_json::to_vec(reply)?;
    bytes.push(b'\n');
    peer.write_all(&bytes).await
}

pub(super) fn unavailable() -> io::Error {
    io::Error::other("The enrolled node could not verify this Android test-phone selection.")
}
