//! The word to the program that shares folders on the home network.
#[cfg(test)]
mod tests;

use crate::{Error, Result};
use serde_json::Value;
use std::{
    io::{self, Read as _, Write as _},
    net::Shutdown,
    os::unix::net::UnixStream,
    path::Path,
    time::Duration,
};

/// Samba has 5 seconds to end its connections, and a router some seconds to answer.
const WAIT: Duration = Duration::from_mins(1);
const MAX_ANSWER: u64 = 4096;

/// Wait until the shares agree with the folder record. Samba runs only while that program runs, so
/// without it nothing is shared.
pub fn follow(socket: &Path) -> Result<()> {
    let mut stream = match UnixStream::connect(socket) {
        Err(error)
            if [io::ErrorKind::NotFound, io::ErrorKind::ConnectionRefused]
                .contains(&error.kind()) =>
        {
            return Ok(());
        }
        stream => stream?,
    };
    let answer = ask(&mut stream).map_err(|error| {
        eprintln!("anima-os-folders: sharing: {error}");
        Error::StillShared
    })?;
    let answer: Value = serde_json::from_slice(&answer).map_err(|_| Error::StillShared)?;
    if answer["ok"] == true {
        Ok(())
    } else {
        Err(Error::StillShared)
    }
}

fn ask(stream: &mut UnixStream) -> io::Result<Vec<u8>> {
    stream.set_read_timeout(Some(WAIT))?;
    stream.write_all(br#"{"action":"follow"}"#)?;
    stream.shutdown(Shutdown::Write)?;
    let mut answer = Vec::new();
    stream.take(MAX_ANSWER).read_to_end(&mut answer)?;
    Ok(answer)
}
