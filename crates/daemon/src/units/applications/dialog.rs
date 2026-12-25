//! The fixed commands of "Manage applications" in one root shell through `pkexec`, so that the
//! system asks for the password one time in its own window: the way of the desktop application,
//! which has no terminal (task H32). The commands are the same as through `sudo`.

use std::io::{self, Write as _};
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

use crate::units::launcher::offer::Offer;
use crate::units::root_shell::SHELL;

const PKEXEC: [&str; 2] = ["/usr/bin/pkexec", "/run/current-system/sw/bin/pkexec"];
/// `pkexec` ends with 126 when the person closes its window, and with 127 when the person is not
/// allowed.
const DISMISSED: [i32; 2] = [126, 127];
const POLL: Duration = Duration::from_millis(100);

/// Why the root shell did not run its commands.
#[derive(Debug, thiserror::Error)]
pub enum DialogError {
    #[error("pkexec was not found: run this command in a terminal")]
    NoPkexec,
    #[error("pkexec could not start: {0}")]
    Start(io::Error),
    #[error("a command as root failed")]
    Failed,
    #[error("the commands as root did not end in time")]
    TimedOut,
}

/// Runs `script` as root after the password in the window of the system.
///
/// # Errors
/// [`DialogError`] when `pkexec` is missing or does not start, a command fails, or the deadline
/// passes.
pub fn run(script: &str, deadline: Duration) -> Result<Offer, DialogError> {
    let pkexec = PKEXEC
        .into_iter()
        .find(|path| Path::new(path).is_file())
        .ok_or(DialogError::NoPkexec)?;
    let mut child = Command::new(pkexec)
        .args([SHELL, "-s"])
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map_err(DialogError::Start)?;
    if let Some(mut input) = child.stdin.take() {
        input
            .write_all(script.as_bytes())
            .map_err(DialogError::Start)?;
    }
    match wait(&mut child, deadline)? {
        0 => Ok(Offer::Done),
        code if DISMISSED.contains(&code) => Ok(Offer::Declined),
        _ => Err(DialogError::Failed),
    }
}

fn wait(child: &mut Child, deadline: Duration) -> Result<i32, DialogError> {
    let started = Instant::now();
    loop {
        match child.try_wait() {
            Ok(Some(status)) => return status.code().ok_or(DialogError::Failed),
            Ok(None) if started.elapsed() < deadline => std::thread::sleep(POLL),
            Ok(None) => {
                let _ = child.kill();
                let _ = child.wait();
                return Err(DialogError::TimedOut);
            }
            Err(error) => return Err(DialogError::Start(error)),
        }
    }
}
