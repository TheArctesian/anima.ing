//! Own the local listener and identify clients before reading their requests.
use std::{
    fs::{self, File, Permissions},
    io,
    os::unix::{
        fs::{FileTypeExt as _, MetadataExt as _, PermissionsExt as _, chown},
        net::{UnixListener, UnixStream},
    },
    path::Path,
    sync::atomic::{AtomicUsize, Ordering},
};

use nix::unistd::{Uid, User};
#[cfg(target_os = "linux")]
use rustix::net::sockopt::socket_peercred;
use rustix::{
    fs::{FlockOperation, Mode, OFlags},
    process::geteuid,
};

pub(super) struct Listener {
    socket: UnixListener,
    _directory: File,
}

impl Listener {
    pub(super) fn bind(directory: &Path, daemon: u32) -> io::Result<Self> {
        let directory_lock = rustix::fs::open(
            directory,
            OFlags::RDONLY | OFlags::NOFOLLOW | OFlags::DIRECTORY | OFlags::CLOEXEC,
            Mode::empty(),
        )?;
        rustix::fs::flock(&directory_lock, FlockOperation::NonBlockingLockExclusive)?;
        let endpoint = directory.join("control.sock");
        let owner = geteuid().as_raw();
        remove_stale(&endpoint, owner)?;
        let socket = UnixListener::bind(&endpoint)?;
        let mode = if daemon == owner {
            0o600
        } else {
            let user = User::from_uid(Uid::from_raw(daemon))?.ok_or(io::ErrorKind::NotFound)?;
            chown(&endpoint, None, Some(user.gid.as_raw()))?;
            0o660
        };
        fs::set_permissions(&endpoint, Permissions::from_mode(mode))?;
        Ok(Self {
            socket,
            _directory: File::from(directory_lock),
        })
    }

    pub(super) fn accept(&self, daemon: u32) -> io::Result<Option<UnixStream>> {
        let (stream, _) = self.socket.accept()?;
        let accepted = peer_user(&stream) == Some(daemon);
        Ok(accepted.then_some(stream))
    }
}

/// The user of the peer, as the operating system gives it.
#[cfg(target_os = "linux")]
fn peer_user(stream: &UnixStream) -> Option<u32> {
    socket_peercred(stream).ok().map(|peer| peer.uid.as_raw())
}

/// The user of the peer, as the operating system gives it.
#[cfg(not(target_os = "linux"))]
fn peer_user(stream: &UnixStream) -> Option<u32> {
    nix::unistd::getpeereid(stream)
        .ok()
        .map(|(user, _)| user.as_raw())
}

fn remove_stale(path: &Path, owner: u32) -> io::Result<()> {
    match fs::symlink_metadata(path) {
        Ok(metadata) if metadata.file_type().is_socket() && metadata.uid() == owner => {
            fs::remove_file(path)
        }
        Ok(_) => Err(io::ErrorKind::PermissionDenied.into()),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(error),
    }
}

const CONNECTIONS: usize = 8;

pub(super) struct Slot<'a>(&'a AtomicUsize);

impl<'a> Slot<'a> {
    pub(super) fn claim(active: &'a AtomicUsize) -> Option<Self> {
        active
            .try_update(Ordering::Relaxed, Ordering::Relaxed, |used| {
                (used < CONNECTIONS).then_some(used + 1)
            })
            .ok()
            .map(|_| Self(active))
    }
}

impl Drop for Slot<'_> {
    fn drop(&mut self) {
        self.0.fetch_sub(1, Ordering::Relaxed);
    }
}
