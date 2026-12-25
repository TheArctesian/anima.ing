//! One root shell for the fixed commands, after the password in the window of the system
//! (`osascript`), for the desktop application.

use std::io::{self, Read as _};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

use super::offer::Error;
use super::{apple_script, docker, script, script_with};
use crate::units::native_jobs::offer::Done;
use crate::units::step::Step;

/// What the window of the system says above the password.
const PROMPT: &str = "Anima needs the password of an administrator to set Manage applications.";
/// How long the window of the system, a start of Docker Desktop and the commands as root may take.
const ADMIN_DEADLINE: Duration = Duration::from_mins(10);
/// With the download and the first start of Docker Desktop.
const DOCKER_DEADLINE: Duration = Duration::from_mins(40);
const OSASCRIPT: &str = "/usr/bin/osascript";
const POLL: Duration = Duration::from_millis(100);
/// The answer of `osascript` when the person closes the window of the password.
const CANCELED: &str = "(-128)";

/// Runs `steps` in one root shell after the password in the window of the system.
pub fn as_root(steps: &[Step], installs: bool) -> Result<Done, Error> {
    let (clean, prompt, deadline) = if installs {
        (docker::clean_steps(), docker::PROMPT, DOCKER_DEADLINE)
    } else {
        (Vec::new(), PROMPT, ADMIN_DEADLINE)
    };
    let script = if clean.is_empty() {
        script(steps)
    } else {
        script_with(steps, &clean)
    };
    let mut errors = tempfile::tempfile().map_err(Error::Temporary)?;
    let mut child = Command::new(OSASCRIPT)
        .args(["-e", &apple_script(&script, prompt)])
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
