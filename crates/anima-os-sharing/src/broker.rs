//! The only writer of the people and of the files of Samba: one bounded request from root on each
//! connection, and a look at the network each time that it changes.
mod events;
#[cfg(test)]
mod tests;

use std::{
    fs::Permissions,
    io::{self, Read, Write as _},
    net::Shutdown,
    os::{
        fd::AsFd as _,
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

use anima_os_folders::known;
use rustix::{
    event::{PollFd, PollFlags, Timespec, poll},
    net::sockopt::socket_peercred,
};
use serde_json::Value;
use zeroize::Zeroizing;

use crate::{
    Error, Result,
    answer::reply,
    host::{Host as _, Linux},
    plan::gate,
    request::{self, MAX_REQUEST, Request},
    sharing::{Paths, Sharing},
};

const SOCKET: &str = known::SHARING_SOCKET;
const RUN: &str = "/run/anima-sharing";
const RECORD: &str = "/persist/anima-sharing/people.json";
const WAIT: Duration = Duration::from_secs(5);
/// Samba has 5 seconds to stop, and the router 3 to answer.
const WORK: Duration = Duration::from_mins(2);
/// Between two looks at the gate, Samba and the folders when nothing happens.
const LOOK: Timespec = Timespec {
    tv_sec: 15,
    tv_nsec: 0,
};

/// # Errors
/// The record is damaged, or a socket cannot be opened. The unit of Samba ends with this one.
pub fn serve() -> Result<()> {
    // Before anything else, so that the ports are closed also when the record is damaged.
    Linux.load_gate(&gate::rules(None))?;
    let paths = Paths {
        record: RECORD.into(),
        folders: (known::RECORD.into(), known::ROOT.into()),
        run: RUN.into(),
    };
    let mut sharing = Sharing::open(paths, Linux)?;
    // Before the first look, so that no change falls between the two.
    let events = events::open()?;
    match std::fs::remove_file(SOCKET) {
        Err(error) if error.kind() != io::ErrorKind::NotFound => return Err(error.into()),
        _ => (),
    }
    let listener = UnixListener::bind(SOCKET)?;
    std::fs::set_permissions(SOCKET, Permissions::from_mode(0o600))?;
    // Samba waits for this unit, so systemd must hear this before Samba starts.
    tell_ready()?;
    loop {
        if let Err(error) = sharing.follow() {
            eprintln!("anima-os-sharing: {error}");
        }
        let mut ends = [
            PollFd::new(&listener, PollFlags::IN),
            PollFd::new(&events, PollFlags::IN),
        ];
        match poll(&mut ends, Some(&LOOK)) {
            Err(rustix::io::Errno::INTR) => continue,
            ready => ready.map_err(io::Error::from)?,
        };
        let asked = ends[0].revents().contains(PollFlags::IN);
        events::drain(events.as_fd());
        if asked {
            let (stream, _) = listener.accept()?;
            if let Err(error) = serve_one(&stream, 0, |request| sharing.act(request)) {
                eprintln!("anima-os-sharing: a request ended early: {error}");
            }
        }
    }
}

/// Samba starts only behind our own table.
///
/// # Errors
/// The table is not there.
pub fn require_gate() -> Result<()> {
    if Linux.has_gate() {
        Ok(())
    } else {
        Err(Error::Command("nft"))
    }
}

/// Ask one request that comes as JSON. Each outcome is one answer as JSON.
#[must_use]
pub fn request(input: impl Read) -> Value {
    let answer = read(input).and_then(|bytes| {
        let stream = UnixStream::connect(SOCKET).map_err(|error| match error.kind() {
            io::ErrorKind::NotFound | io::ErrorKind::ConnectionRefused => Error::NotRunning,
            _ => Error::Io(error),
        })?;
        exchange(&stream, &bytes)
    });
    answer.unwrap_or_else(|error| reply(Err(error)))
}

fn exchange(mut stream: &UnixStream, request: &[u8]) -> Result<Value> {
    stream.set_read_timeout(Some(WORK))?;
    stream.write_all(request)?;
    stream.shutdown(Shutdown::Write)?;
    let mut answer = Vec::new();
    stream.read_to_end(&mut answer)?;
    // A broker that stopped during its work gives nothing. It is not known what is done.
    serde_json::from_slice(&answer)
        .map_err(|_| io::Error::from(io::ErrorKind::UnexpectedEof).into())
}

fn read(input: impl Read) -> Result<Zeroizing<Vec<u8>>> {
    // Room for all, so that the text never moves and leaves a password in the memory.
    let room = usize::try_from(MAX_REQUEST).unwrap_or_default() + 1;
    let mut bytes = Zeroizing::new(Vec::with_capacity(room));
    input.take(MAX_REQUEST).read_to_end(&mut bytes)?;
    if bytes.len() as u64 == MAX_REQUEST {
        return Err(Error::BadRequest("The request is too long."));
    }
    Ok(bytes)
}

fn serve_one(
    mut stream: &UnixStream,
    owner: u32,
    act: impl FnOnce(Request) -> Result<Value>,
) -> Result<()> {
    let peer = socket_peercred(stream).map_err(io::Error::from)?;
    if peer.uid.as_raw() != owner {
        return Err(Error::BadRequest("The caller may not change the people."));
    }
    stream.set_read_timeout(Some(WAIT))?;
    stream.set_write_timeout(Some(WAIT))?;
    let bytes = read(stream);
    // The caller told a person that it failed, and the person can have changed the plan.
    if gave_up(stream)? {
        return Ok(());
    }
    let result = bytes.and_then(|bytes| request::parse(&bytes)).and_then(act);
    Ok(stream.write_all(format!("{}\n", reply(result)).as_bytes())?)
}

/// Whether the caller closed both directions. One that only ended its request still waits.
fn gave_up(caller: &UnixStream) -> Result<bool> {
    let mut ends = [PollFd::new(caller, PollFlags::empty())];
    poll(&mut ends, Some(&Timespec::default())).map_err(io::Error::from)?;
    let closed = PollFlags::HUP | PollFlags::ERR;
    Ok(ends[0].revents().intersects(closed))
}

fn tell_ready() -> Result<()> {
    let Some(socket) = std::env::var_os("NOTIFY_SOCKET") else {
        return Ok(());
    };
    let address = match socket.as_bytes().strip_prefix(b"@") {
        Some(name) => SocketAddr::from_abstract_name(name)?,
        None => SocketAddr::from_pathname(Path::new(&socket))?,
    };
    UnixDatagram::unbound()?.send_to_addr(b"READY=1", &address)?;
    Ok(())
}
