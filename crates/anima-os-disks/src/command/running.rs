//! A command that can take days, such as a rebuild. The caller looks at it from time to time.
use super::{MAX_BYTES, code, prepared, succeeded};
use crate::{Error, Result};
use std::{
    io::{Read as _, Write as _},
    process::{Child, Stdio},
    thread::JoinHandle,
};

pub struct Running {
    program: &'static str,
    child: Child,
    output: Option<JoinHandle<Vec<u8>>>,
}

/// Start a command. Its diagnostics go to the journal.
///
/// # Errors
/// The command does not start.
pub fn start(program: &'static str, arguments: &[&str]) -> Result<Running> {
    let mut child = prepared(program, arguments)?
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .spawn()?;
    let output = child.stdout.take().map(|stdout| {
        std::thread::spawn(move || {
            let mut bytes = Vec::new();
            // A report that cannot be read is empty, and no reader takes an empty one for success.
            let _ = stdout.take(MAX_BYTES).read_to_end(&mut bytes);
            bytes
        })
    });
    Ok(Running {
        program,
        child,
        output,
    })
}

impl Running {
    /// The exit code and the output, or `None` while the command still runs.
    ///
    /// # Errors
    /// The command was ended by a signal, or cannot be observed.
    pub fn ended(&mut self) -> Result<Option<(u8, Vec<u8>)>> {
        let Some(status) = self.child.try_wait()? else {
            return Ok(None);
        };
        let bytes = self
            .output
            .take()
            .and_then(|reader| reader.join().ok())
            .unwrap_or_default();
        Ok(Some((code(self.program, status)?, bytes)))
    }
}

/// Run a short command that reads its instructions from standard input.
///
/// # Errors
/// The command does not start, does not take its input, or fails.
pub fn run_with_input(program: &'static str, arguments: &[&str], input: &str) -> Result<()> {
    let mut child = prepared(program, arguments)?
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .spawn()?;
    let written = child
        .stdin
        .take()
        .ok_or(Error::Command(program))?
        .write_all(input.as_bytes());
    let status = child.wait()?;
    succeeded(program, status)?;
    Ok(written?)
}

#[cfg(test)]
mod tests {
    use super::{run_with_input, start};
    use std::{thread, time::Duration};

    #[test]
    fn a_long_command_is_watched_until_it_ends_with_its_own_code() {
        let mut running = start("sh", &["-c", "sleep 0.2; echo report; exit 3"]).expect("a start");
        assert_eq!(running.ended().expect("a look"), None);
        let ended = loop {
            if let Some(ended) = running.ended().expect("a look") {
                break ended;
            }
            thread::sleep(Duration::from_millis(20));
        };
        assert_eq!(ended, (3, b"report\n".to_vec()));
    }

    #[test]
    fn a_command_gets_its_instructions_and_its_failure_is_seen() {
        assert!(run_with_input("grep", &["-q", "label: gpt"], "label: gpt\n").is_ok());
        assert!(run_with_input("grep", &["-q", "label: gpt"], "label: dos\n").is_err());
    }
}
