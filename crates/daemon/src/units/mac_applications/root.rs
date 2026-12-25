//! One root shell for the fixed commands, after the password in the window of the system
//! (`osascript`), for the desktop application.

use std::io::{self, Read as _};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

use super::offer::Error;
use super::{apple_script, docker};
use crate::units::native_jobs::offer::Done;

/// What the window of the system says above the password.
const PROMPT: &str = "Anima needs the password of an administrator to set Manage applications.";
const OSASCRIPT: &str = "/usr/bin/osascript";
const POLL: Duration = Duration::from_millis(100);
/// The answer of `osascript` when the person closes the window of the password.
const CANCELED: &str = "(-128)";

/// Runs `script` in one root shell after the password in the window of the system. `installs`: it
/// installs Docker Desktop, so the window names the agreement of Docker.
pub fn as_root(script: &str, installs: bool, deadline: Duration) -> Result<Done, Error> {
    let prompt = if installs { docker::PROMPT } else { PROMPT };
    let mut errors = tempfile::tempfile().map_err(Error::Temporary)?;
    let mut child = Command::new(OSASCRIPT)
        .args(["-e", &apple_script(script, prompt)])
        .env_clear()
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(errors.try_clone().map_err(Error::Temporary)?)
        .spawn()
        .map_err(Error::Temporary)?;
    let succeeded = wait(&mut child, deadline)?;
    if succeeded {
        return Ok(Done::Changed);
    }
    let mut said = String::new();
    io::Seek::rewind(&mut errors).map_err(Error::Temporary)?;
    errors
        .take(4096)
        .read_to_string(&mut said)
        .map_err(Error::Temporary)?;
    if said.contains(CANCELED) {
        Ok(Done::Declined)
    } else {
        Err(Error::Failed)
    }
}

fn wait(child: &mut Child, deadline: Duration) -> Result<bool, Error> {
    let started = Instant::now();
    loop {
        match child.try_wait() {
            Ok(Some(status)) => return Ok(status.success()),
            Ok(None) if started.elapsed() < deadline => std::thread::sleep(POLL),
            Ok(None) => {
                let _ = child.kill();
                let _ = child.wait();
                return Err(Error::TimedOut);
            }
            Err(error) => return Err(Error::Temporary(error)),
        }
    }
}
