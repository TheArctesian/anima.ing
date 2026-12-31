//! The word to the program that shares folders on the home network.
#[cfg(test)]
mod tests;

use crate::{Error, Result, known};
use serde_json::Value;
use std::{
    io::{self, Read as _, Write as _},
    net::Shutdown,
    os::unix::net::UnixStream,
    path::PathBuf,
    process::Command,
    time::{Duration, Instant},
};

/// Samba has 5 seconds to end its connections, and a router some seconds to answer.
const WAIT: Duration = Duration::from_mins(1);
const MAX_ANSWER: u64 = 4096;

pub struct Shares {
    socket: PathBuf,
    /// Whether Samba is known to be stopped.
    are_closed: fn() -> bool,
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

    /// Wait until the shares agree with the folder record. When that program does not run, only a
    /// stopped Samba is proof: the program reads the record again before it starts Samba.
    pub fn follow(&self) -> Result<()> {
        let began = Instant::now();
        loop {
            match UnixStream::connect(&self.socket) {
                Err(error)
                    if [io::ErrorKind::NotFound, io::ErrorKind::ConnectionRefused]
                        .contains(&error.kind()) =>
                {
                    if (self.are_closed)() {
                        return Ok(());
                    }
                }
                Ok(mut stream) => return agree(&mut stream),
                Err(error) => return Err(unsure(&error)),
            }
            if began.elapsed() >= self.patience {
                return Err(Error::StillShared);
            }
            std::thread::sleep(Duration::from_millis(200));
        }
    }
}

fn agree(stream: &mut UnixStream) -> Result<()> {
    let answer = ask(stream).map_err(|error| unsure(&error))?;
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
fn samba_is_stopped() -> bool {
    let mut question = Command::new("timeout");
    question.args(["10", "systemctl", "is-active", known::SAMBA]);
    let answer = question.output().map(|output| output.stdout);
    answer.is_ok_and(|word| [&b"inactive"[..], b"failed"].contains(&word.trim_ascii()))
}

fn ask(stream: &mut UnixStream) -> io::Result<Vec<u8>> {
    stream.set_read_timeout(Some(WAIT))?;
    stream.write_all(br#"{"action":"follow"}"#)?;
    stream.shutdown(Shutdown::Write)?;
    let mut answer = Vec::new();
    stream.take(MAX_ANSWER).read_to_end(&mut answer)?;
    Ok(answer)
}
