//! One run of the program of the engine, inside a time limit.

use std::{
    io::Read as _,
    os::unix::process::CommandExt as _,
    path::Path,
    process::{Child, Command, ExitStatus, Stdio},
    thread,
    time::Duration,
};

use rustix::process::{Pid, Signal, kill_process_group};

use super::Fault;
use crate::stop::Until;

const PAUSE: Duration = Duration::from_millis(20);

/// The output of the command. What it writes to its error output is dropped, because it can
/// hold a value of the environment file.
pub(super) fn run(program: &Path, arguments: &[&str], until: &Until<'_>) -> Result<String, Fault> {
    let mut child = Command::new(program)
        .args(arguments)
        .env_remove("DOCKER_HOST")
        .env_remove("DOCKER_CONTEXT")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        // A signal for the runner does not end the command of the clean-up.
        .process_group(0)
        .spawn()
        .map_err(|_| Fault::Unusable)?;
    let mut output = child.stdout.take().ok_or(Fault::Unusable)?;
    let reader = thread::spawn(move || {
        let mut text = String::new();
        output.read_to_string(&mut text).map(|_| text)
    });
    let status = wait(&mut child, until)?;
    if !status.success() {
        return Err(Fault::Refused);
    }
    match reader.join() {
        Ok(Ok(text)) => Ok(text),
        _ => Err(Fault::Unusable),
    }
}

fn wait(child: &mut Child, until: &Until<'_>) -> Result<ExitStatus, Fault> {
    loop {
        if let Some(status) = child.try_wait().map_err(|_| Fault::Unusable)? {
            return Ok(status);
        }
        let ended = if until.stopped() {
            Some(Fault::Stopped)
        } else if until.left().is_zero() {
            Some(Fault::Late)
        } else {
            None
        };
        if let Some(fault) = ended {
            // It can have ended by itself since the last look.
            let _ = kill_process_group(Pid::from_child(child), Signal::KILL);
            child.wait().map_err(|_| Fault::Unusable)?;
            return Err(fault);
        }
        thread::sleep(PAUSE);
    }
}
