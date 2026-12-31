//! The only writer of the folders: one bounded request from root on each connection.
mod agreement;
mod clock;
mod desk;
mod sharing;
#[cfg(test)]
mod tests;

use crate::{
    Error, Request, Result,
    answer::{answer, reply},
    btrfs::Btrfs,
    folders::Folders,
    known::{RECORD, ROOT},
    request::MAX_REQUEST,
    socket::{gave_up, is_from, listen, tell_ready},
    volumes::Volumes,
};
use agreement::Agreement;
use anima_os_maintenance::Admission;
use desk::{Door, Work, serve_all};
use serde_json::Value;
use sharing::Shares;
use std::{
    io::{self, BufRead as _, BufReader, Read as _, Write as _},
    iter,
    os::unix::net::UnixStream,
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
    let mut folders = Folders::open(root, Path::new(RECORD), Btrfs::new(root))?;
    let listener = listen(Path::new(SOCKET))?;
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
    let shares = Shares::of_this_server();
    let mut agreement = Agreement::new(move || shares.follow());
    if let Err(error) = agreement.reach(folders.known()) {
        eprintln!("anima-os-folders: {error}");
    }
    let callers = iter::from_fn(move || Some(listener.accept().map(|(caller, _)| caller)));
    let door = Door {
        open: move || Btrfs::new(root),
        owner: 0,
    };
    let work = Work {
        folders,
        act,
        agreement,
    };
    serve_all(callers, door, work)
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
    let _maintenance = if request.only_notes() {
        None
    } else {
        Some(Admission::configuration().map_err(|_| Error::Busy)?)
    };
    let now = clock::synchronized_now();
    // The clock can take seconds to answer.
    if gave_up(caller)? {
        return Err(Error::BadRequest("The caller did not wait."));
    }
    answer(folders, request, now)
}

/// The request of a caller, or why it is not one. `None` when the caller did not wait.
fn receive(stream: &UnixStream, owner: u32) -> Result<Option<Result<Request>>> {
    if !is_from(stream, owner)? {
        return Err(Error::BadRequest("The caller may not change folders."));
    }
    stream.set_read_timeout(Some(WAIT))?;
    stream.set_write_timeout(Some(WAIT))?;
    let line = read_line(stream, MAX_REQUEST);
    if gave_up(stream)? {
        return Ok(None);
    }
    Ok(Some(
        line.and_then(|line| Ok(serde_json::from_slice(&line)?)),
    ))
}

fn send(mut stream: &UnixStream, result: Result<Value>) -> Result<()> {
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
