//! The only writer of the folders: one bounded request from root on each connection.
mod clock;
mod sharing;
#[cfg(test)]
mod tests;

use crate::{
    Error, Request, Result,
    answer::{answer, reply},
    btrfs::Btrfs,
    folders::Folders,
    known::{self, RECORD, ROOT},
    request::MAX_REQUEST,
    volumes::Volumes,
};
use anima_os_maintenance::Admission;
use rustix::{
    event::{PollFd, PollFlags, Timespec, poll},
    net::sockopt::socket_peercred,
};
use serde_json::Value;
use std::{
    ffi::OsStr,
    fs::Permissions,
    io::{self, BufRead as _, BufReader, Read as _, Write as _},
    os::{
        linux::net::SocketAddrExt as _,
        unix::{
            ffi::OsStrExt as _,
            fs::PermissionsExt as _,
            net::{SocketAddr, UnixDatagram, UnixListener, UnixStream},
        },
    },
    path::Path,
    time::Duration,
};

const SOCKET: &str = "/run/anima-folders/broker.sock";
const MAX_REPLY: u64 = 1 << 20;
const WAIT: Duration = Duration::from_secs(5);
/// Erasing a folder can wait for the drive.
const WORK: Duration = Duration::from_mins(30);

/// # Errors
/// The record is damaged, or the socket cannot be opened.
pub fn serve() -> Result<()> {
    let root = Path::new(ROOT);
    let mut folders = Folders::open(root, Path::new(RECORD), Btrfs { root })?;
    match std::fs::remove_file(SOCKET) {
        Err(error) if error.kind() != io::ErrorKind::NotFound => return Err(error.into()),
        _ => (),
    }
    let listener = UnixListener::bind(SOCKET)?;
    std::fs::set_permissions(SOCKET, Permissions::from_mode(0o600))?;
    tell_ready(std::env::var_os("NOTIFY_SOCKET").as_deref())?;
    // After the word to systemd: a drive that answers slowly for many folders would else pass the
    // time limit of the start, at each start again. Requests wait at the socket until this ends.
    let unsettled = folders.settle();
    // During maintenance the daily run or the next start does this.
    if let Ok(_maintenance) = Admission::configuration() {
        folders.finish_erases();
    }
    for difference in unsettled.iter().chain(&folders.differences()) {
        eprintln!("anima-os-folders: {difference:?}");
    }
    // A stop can fall between a change and the word about it.
    let sharing = Path::new(known::SHARING_SOCKET);
    if let Err(error) = sharing::follow(sharing) {
        eprintln!("anima-os-folders: {error}");
    }
    loop {
        let (stream, _) = listener.accept()?;
        let act = |request| {
            let before = folders.known();
            let answered = act(&mut folders, request, &stream);
            // Also after an error: the record can have changed before it.
            tell(sharing, answered, before != folders.known())
        };
        if let Err(error) = serve_one(&stream, 0, act) {
            eprintln!("anima-os-folders: a request ended early: {error}");
        }
    }
}

/// A caller hears of a folder that is removed or has another name only when the network agrees.
fn tell(sharing: &Path, answered: Result<Value>, changed: bool) -> Result<Value> {
    let told = if changed {
        sharing::follow(sharing)
    } else {
        Ok(())
    };
    answered.and_then(|answer| told.map(|()| answer))
}

/// Changes wait outside maintenance; the lock is held only for this one change.
fn act<V: Volumes>(
    folders: &mut Folders<V>,
    request: Request,
    caller: &UnixStream,
) -> Result<Value> {
    if request.only_reads() {
        return answer(folders, request, None);
    }
    let _maintenance = Admission::configuration().map_err(|_| Error::Busy)?;
    let now = clock::synchronized_now();
    // The clock can take seconds to answer.
    if gave_up(caller)? {
        return Err(Error::BadRequest("The caller did not wait."));
    }
    answer(folders, request, now)
}

/// Whether the caller closed its end. One that only sent its last byte still waits.
fn gave_up(caller: &UnixStream) -> Result<bool> {
    let mut ends = [PollFd::new(caller, PollFlags::empty())];
    poll(&mut ends, Some(&Timespec::default())).map_err(io::Error::from)?;
    let closed = PollFlags::HUP | PollFlags::ERR;
    Ok(ends[0].revents().intersects(closed))
}

/// Tell systemd that the socket is open, so that a unit after this one finds it.
fn tell_ready(socket: Option<&OsStr>) -> Result<()> {
    let Some(socket) = socket else {
        return Ok(());
    };
    let address = match socket.as_bytes().strip_prefix(b"@") {
        Some(name) => SocketAddr::from_abstract_name(name)?,
        None => SocketAddr::from_pathname(socket)?,
    };
    UnixDatagram::unbound()?.send_to_addr(b"READY=1", &address)?;
    Ok(())
}

fn serve_one(
    mut stream: &UnixStream,
    owner: u32,
    act: impl FnOnce(Request) -> Result<Value>,
) -> Result<()> {
    let peer = socket_peercred(stream).map_err(io::Error::from)?;
    if peer.uid.as_raw() != owner {
        return Err(Error::BadRequest("The caller may not change folders."));
    }
    stream.set_read_timeout(Some(WAIT))?;
    stream.set_write_timeout(Some(WAIT))?;
    let line = read_line(stream, MAX_REQUEST);
    // The request can have waited here for minutes. Its caller told a person that it failed, and
    // something new can have the same name now.
    if gave_up(stream)? {
        return Ok(());
    }
    let result = line
        .and_then(|line| Ok(serde_json::from_slice(&line)?))
        .and_then(act);
    let mut bytes = serde_json::to_vec(&reply(result))?;
    bytes.push(b'\n');
    Ok(stream.write_all(&bytes)?)
}

/// Send one request to the broker and wait for its result.
///
/// # Errors
/// The broker does not run, or its reply is not complete.
pub fn ask(request: &Request) -> Result<Value> {
    let stream = UnixStream::connect(SOCKET).map_err(|error| match error.kind() {
        io::ErrorKind::NotFound | io::ErrorKind::ConnectionRefused => Error::NotRunning,
        _ => Error::Io(error),
    })?;
    exchange(&stream, request)
}

fn exchange(mut stream: &UnixStream, request: &Request) -> Result<Value> {
    stream.set_read_timeout(Some(WORK))?;
    let mut bytes = serde_json::to_vec(request)?;
    bytes.push(b'\n');
    stream.write_all(&bytes)?;
    let line = read_line(stream, MAX_REPLY).map_err(|error| match error {
        // The broker stopped during its work. It is not known what is done.
        Error::BadRequest(_) => Error::Io(io::ErrorKind::UnexpectedEof.into()),
        error => error,
    })?;
    Ok(serde_json::from_slice(&line)?)
}

fn read_line(stream: &UnixStream, limit: u64) -> Result<Vec<u8>> {
    let mut line = Vec::new();
    BufReader::new(stream)
        .take(limit)
        .read_until(b'\n', &mut line)?;
    if line.last() == Some(&b'\n') {
        Ok(line)
    } else {
        Err(Error::BadRequest(
            "The request is too long or not complete.",
        ))
    }
}
