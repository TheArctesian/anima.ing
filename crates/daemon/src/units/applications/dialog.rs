//! The fixed commands of "Manage applications" in one root shell through `pkexec`, so that the
//! system asks for the password one time in its own window: the way of the desktop application,
//! which has no terminal (task H32). The commands are the same as through `sudo`.

use std::io::{self, Write as _};
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

use crate::units::launcher::ADMIN_DEADLINE;
use crate::units::launcher::offer::Offer;
use crate::units::step::Step;

const PKEXEC: [&str; 2] = ["/usr/bin/pkexec", "/run/current-system/sw/bin/pkexec"];
const SHELL: &str = "/bin/sh";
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

/// The shell text of `steps`: it stops at the first failure of a step that must not fail.
#[must_use]
pub fn script(steps: &[Step]) -> String {
    let mut text = String::from("set -u\n");
    for step in steps {
        let words: Vec<String> = std::iter::once(step.program.to_owned())
            .chain(step.args.iter().cloned())
            .map(|word| quoted(&word))
            .collect();
        let end = if step.may_fail {
            " || true"
        } else {
            " || exit 1"
        };
        text.push_str(&words.join(" "));
        text.push_str(end);
        text.push('\n');
    }
    text
}

/// Runs `steps` as root after the password in the window of the system.
///
/// # Errors
/// [`DialogError`] when `pkexec` is missing or does not start, a step fails, or the deadline
/// passes.
pub fn run(steps: &[Step]) -> Result<Offer, DialogError> {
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
            .write_all(script(steps).as_bytes())
            .map_err(DialogError::Start)?;
    }
    match wait(&mut child, ADMIN_DEADLINE)? {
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

/// One word for the shell, in single quotes.
fn quoted(word: &str) -> String {
    format!("'{}'", word.replace('\'', r"'\''"))
}
