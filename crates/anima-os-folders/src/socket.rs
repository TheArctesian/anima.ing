//! The socket of a broker: a service of this server that takes requests only from root.
use rustix::{
    event::{PollFd, PollFlags, Timespec, poll},
    net::sockopt::socket_peercred,
};
use std::{
    ffi::OsStr,
    fs::{self, Permissions},
    io,
    os::{
        linux::net::SocketAddrExt as _,
        unix::{
            ffi::OsStrExt as _,
            fs::PermissionsExt as _,
            net::{SocketAddr, UnixDatagram, UnixListener, UnixStream},
        },
    },
    path::Path,
};

/// Open the socket. One of an earlier run is only a name.
///
/// # Errors
/// The socket cannot be opened.
pub fn listen(path: &Path) -> io::Result<UnixListener> {
    match fs::remove_file(path) {
        Err(error) if error.kind() != io::ErrorKind::NotFound => return Err(error),
        _ => (),
    }
    let listener = UnixListener::bind(path)?;
    fs::set_permissions(path, Permissions::from_mode(0o600))?;
    Ok(listener)
}

/// Tell systemd that the socket is open, so that a unit after this one finds it. `systemd` is the
/// variable `NOTIFY_SOCKET`.
///
/// # Errors
/// Systemd does not take the word.
pub fn tell_ready(systemd: Option<&OsStr>) -> io::Result<()> {
    let Some(socket) = systemd else {
        return Ok(());
    };
    let address = match socket.as_bytes().strip_prefix(b"@") {
        Some(name) => SocketAddr::from_abstract_name(name)?,
        None => SocketAddr::from_pathname(socket)?,
    };
    UnixDatagram::unbound()?.send_to_addr(b"READY=1", &address)?;
    Ok(())
}

/// Whether this account opened the connection.
///
/// # Errors
/// The kernel does not say who did.
pub fn is_from(caller: &UnixStream, account: u32) -> io::Result<bool> {
    Ok(socket_peercred(caller)?.uid.as_raw() == account)
}

/// Whether the caller closed its end. One that only sent its last byte still waits.
///
/// # Errors
/// The state of the connection cannot be read.
pub fn gave_up(caller: &UnixStream) -> io::Result<bool> {
    let mut ends = [PollFd::new(caller, PollFlags::empty())];
    poll(&mut ends, Some(&Timespec::default()))?;
    let closed = PollFlags::HUP | PollFlags::ERR;
    Ok(ends[0].revents().intersects(closed))
}
