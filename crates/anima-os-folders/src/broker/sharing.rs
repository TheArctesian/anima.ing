//! The word to the program that shares folders on the home network.
#[cfg(test)]
mod tests;

use crate::{Error, Result, known};
use rustix::net::{
    self, AddressFamily, SocketAddrUnix, SocketFlags, SocketType, socket_with,
    sockopt::{Timeout, set_socket_timeout},
};
use serde_json::Value;
use std::{
    io::{self, Read as _, Write as _},
    net::Shutdown,
    os::unix::net::UnixStream,
    path::{Path, PathBuf},
    process::Command,
    time::{Duration, Instant},
};

/// A question that has no time left still gets this much, because zero is no limit.
const LEAST: Duration = Duration::from_millis(100);
const MAX_ANSWER: u64 = 4096;

pub struct Shares {
    socket: PathBuf,
    /// Whether Samba is known to be stopped.
    are_closed: fn(Duration) -> bool,
    /// How long that program and Samba have to stop or to start again.
    patience: Duration,
}

impl Shares {
    pub fn of_this_server() -> Self {
        Self {
            socket: known::SHARING_SOCKET.into(),
            are_closed: samba_is_stopped,
            patience: Duration::from_secs(15),
        }
    }

    /// Wait until the shares agree with the folder record, and no longer than `limit`. When that program does not run, only a
    /// stopped Samba is proof: the program reads the record again before it starts Samba.
    pub fn follow(&self, limit: Duration) -> Result<()> {
        let began = Instant::now();
        let left = || limit.saturating_sub(began.elapsed()).max(LEAST);
        loop {
            match connect(&self.socket, left()) {
                Err(error)
                    if [io::ErrorKind::NotFound, io::ErrorKind::ConnectionRefused]
                        .contains(&error.kind()) =>
                {
                    if (self.are_closed)(left()) {
                        return Ok(());
                    }
                }
                Ok(mut stream) => return agree(&mut stream, left()),
                Err(error) => return Err(unsure(&error)),
            }
            if began.elapsed() >= self.patience.min(limit) {
                return Err(Error::StillShared);
            }
            std::thread::sleep(Duration::from_millis(200));
        }
    }
}

/// A program that hangs takes no connection, and the queue at its socket gets full. `UnixStream` would
/// wait there for ever.
fn connect(path: &Path, limit: Duration) -> io::Result<UnixStream> {
    let flags = SocketFlags::CLOEXEC;
    let socket = socket_with(AddressFamily::UNIX, SocketType::STREAM, flags, None)?;
    set_socket_timeout(&socket, Timeout::Send, Some(limit))?;
    net::connect(&socket, &SocketAddrUnix::new(path)?)?;
    Ok(socket.into())
}

fn agree(stream: &mut UnixStream, limit: Duration) -> Result<()> {
    let answer = ask(stream, limit).map_err(|error| unsure(&error))?;
    let answer: Value = serde_json::from_slice(&answer).map_err(|_| Error::StillShared)?;
    if answer["ok"] == true {
        Ok(())
    } else {
        Err(Error::StillShared)
    }
}

fn unsure(error: &io::Error) -> Error {
    eprintln!("anima-os-folders: sharing: {error}");
    Error::StillShared
}

/// A unit that starts or stops is neither of the two words, and a question that fails gives none.
fn samba_is_stopped(limit: Duration) -> bool {
    let mut question = Command::new("timeout");
    let limit = limit.min(Duration::from_secs(10)).as_secs_f32().to_string();
    question.args([&*limit, "systemctl", "is-active", known::SAMBA]);
    let answer = question.output().map(|output| output.stdout);
    answer.is_ok_and(|word| [&b"inactive"[..], b"failed"].contains(&word.trim_ascii()))
}

fn ask(stream: &mut UnixStream, limit: Duration) -> io::Result<Vec<u8>> {
    stream.set_read_timeout(Some(limit))?;
    stream.write_all(br#"{"action":"follow"}"#)?;
    stream.shutdown(Shutdown::Write)?;
    let mut answer = Vec::new();
    stream.take(MAX_ANSWER).read_to_end(&mut answer)?;
    Ok(answer)
}
