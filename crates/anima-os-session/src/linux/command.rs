use super::{Error, Result};
use std::{process::Stdio, time::Duration};
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    process::Command,
};

pub async fn run(
    program: &str,
    args: &[&str],
    input: Option<&[u8]>,
    seconds: u64,
) -> Result<String> {
    let (status, text, errors) = capture(program, args, input, seconds).await?;
    if status != Some(0) {
        return Err(failure(program, &errors));
    }
    Ok(text)
}

/// The error of a program that exited with a failure: its program name and the last line it wrote
/// to its error output, so that the operator sees why the step stopped.
fn failure(program: &str, errors: &str) -> Error {
    let name = program.rsplit('/').next().unwrap_or(program);
    if let Some(line) = reason(errors) {
        eprintln!("anima-os-session: {name} failed: {line}");
        Error::Failed(format!("{name}: {line}"))
    } else {
        eprintln!("anima-os-session: {name} failed without a message");
        Error::Refused("The operation failed. Check the connection and try again.")
    }
}

/// The last line of an error output that is safe to show: printable, at most 240 characters,
/// and without a long run of token characters, which could be a credential.
fn reason(errors: &str) -> Option<String> {
    let line: String = errors
        .lines()
        .rev()
        .map(str::trim)
        .find(|line| !line.is_empty())?
        .chars()
        .filter(|letter| !letter.is_control())
        .take(240)
        .collect();
    let mut run = 0;
    for letter in line.chars() {
        run = if letter.is_ascii_alphanumeric() || "+/=_-".contains(letter) {
            run + 1
        } else {
            0
        };
        if run >= 32 {
            return None;
        }
    }
    Some(line)
}

/// The exits of a program that says on its standard output why it refused: refused, busy, and a plan
/// that is too old or does not fit any more.
const REFUSALS: std::ops::RangeInclusive<i32> = 3..=5;

/// As `run`, with the exit and the text of a refusal for a caller that reads its code.
pub async fn refusable(
    program: &str,
    args: &[&str],
    input: Option<&[u8]>,
    seconds: u64,
) -> Result<std::result::Result<String, (i32, String)>> {
    let (status, text, errors) = capture(program, args, input, seconds).await?;
    match status {
        Some(0) => Ok(Ok(text)),
        Some(code) if REFUSALS.contains(&code) => Ok(Err((code, text))),
        _ => Err(failure(program, &errors)),
    }
}

pub async fn unit_state(name: &str) -> String {
    match run(
        "systemctl",
        &["show", "--property=ActiveState", "--value", "--", name],
        None,
        3,
    )
    .await
    {
        Ok(value)
            if ["active", "inactive", "failed", "activating", "deactivating"]
                .contains(&value.as_str()) =>
        {
            value
        }
        _ => "unknown".into(),
    }
}

pub async fn json_reply(program: &str, args: &[&str], seconds: u64) -> Result<serde_json::Value> {
    let (_, text, _) = capture(program, args, None, seconds).await?;
    Ok(serde_json::from_str(&text)?)
}

/// As `json_reply`, with an input. The error output is not kept, because it could quote the input.
pub async fn json_answer(
    program: &str,
    args: &[&str],
    input: Option<&[u8]>,
    seconds: u64,
) -> Result<serde_json::Value> {
    let (_, text, _) = capture(program, args, input, seconds).await?;
    Ok(serde_json::from_str(&text)?)
}

/// The exit status of a program, or `None` when it still ran after `limit` and was let go.
pub async fn exit_status(program: &str, args: &[&str], limit: Duration) -> Result<Option<i32>> {
    let ended = capture(program, args, None, limit.as_secs() + 1);
    match tokio::time::timeout(limit, ended).await {
        Ok(ended) => Ok(Some(ended?.0.unwrap_or(1))),
        Err(_) => Ok(None),
    }
}

pub(super) async fn partial_stdout(program: &str, args: &[&str], seconds: u64) -> Result<String> {
    let (_, text, _) = capture(program, args, None, seconds).await?;
    Ok(text)
}

async fn capture(
    program: &str,
    args: &[&str],
    input: Option<&[u8]>,
    seconds: u64,
) -> Result<(Option<i32>, String, String)> {
    let mut child = Command::new(program)
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .kill_on_drop(true)
        .spawn()?;
    let mut stdin = child
        .stdin
        .take()
        .ok_or(Error::Refused("Operation input unavailable."))?;
    let stdout = child
        .stdout
        .take()
        .ok_or(Error::Refused("Operation output unavailable."))?;
    let stderr = child
        .stderr
        .take()
        .ok_or(Error::Refused("Operation output unavailable."))?;
    let request = async {
        let write = async {
            if let Some(input) = input {
                stdin.write_all(input).await?;
            }
            drop(stdin);
            Ok::<_, std::io::Error>(())
        };
        let ((), bytes, errors) = tokio::try_join!(write, bounded(stdout), bounded(stderr))?;
        let status = child.wait().await?.code();
        let text = String::from_utf8(bytes)
            .map_err(|_| Error::Refused("Operation returned invalid text."))?;
        let errors = String::from_utf8(errors)
            .map_err(|_| Error::Refused("Operation returned invalid text."))?;
        Ok((status, text.trim().to_owned(), errors.trim().to_owned()))
    };
    let result = tokio::time::timeout(Duration::from_secs(seconds), request)
        .await
        .unwrap_or(Err(Error::TimedOut));
    if result.is_err() && child.try_wait()?.is_none() {
        child.kill().await?;
    }
    result
}

async fn bounded(reader: impl tokio::io::AsyncRead + Unpin) -> std::io::Result<Vec<u8>> {
    let mut bytes = Vec::new();
    reader.take(1_048_577).read_to_end(&mut bytes).await?;
    if bytes.len() > 1_048_576 {
        return Err(std::io::Error::new(
            std::io::ErrorKind::FileTooLarge,
            "Operation output exceeded its limit.",
        ));
    }
    Ok(bytes)
}

pub async fn streams(program: &str, args: &[&str], seconds: u64) -> Result<(String, String)> {
    let (status, output, errors) = capture(program, args, None, seconds).await.map_err(|error| {
        if matches!(&error, Error::Io(cause) if cause.kind() == std::io::ErrorKind::FileTooLarge) {
            Error::Refused("This log selection is too large. Choose fewer lines.")
        } else {
            error
        }
    })?;
    if status != Some(0) {
        return Err(Error::Refused(
            "Container logs are unavailable. Refresh the inventory and retry.",
        ));
    }
    Ok((output, errors))
}

pub fn lock(path: &str) -> Result<std::fs::File> {
    use std::os::unix::fs::OpenOptionsExt;
    let file = std::fs::OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .mode(0o600)
        .custom_flags(nix::libc::O_NOFOLLOW)
        .open(path)?;
    file.try_lock().map_err(|_| {
        Error::Refused("Another operation is already running. Wait for it to finish.")
    })?;
    Ok(file)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn a_failed_program_names_itself_and_its_last_error_line() {
        let error = run(
            "/bin/sh",
            &[
                "-c",
                "echo detail >&2; echo 'Error: Secrets were required.' >&2; exit 4",
            ],
            None,
            5,
        )
        .await
        .expect_err("the program failed");
        assert_eq!(
            error.to_string(),
            "The operation failed: sh: Error: Secrets were required."
        );
    }

    #[tokio::test]
    async fn a_failed_program_without_a_message_keeps_the_general_text() {
        let error = run("/bin/sh", &["-c", "exit 1"], None, 5)
            .await
            .expect_err("the program failed");
        assert_eq!(
            error.to_string(),
            "The operation failed. Check the connection and try again."
        );
    }

    #[test]
    fn an_error_line_that_could_hold_a_credential_is_not_shown() {
        assert_eq!(
            reason("invite ab12CD34ef56GH78ij90KL12mn34OP56qr rejected"),
            None
        );
        assert_eq!(
            reason("\n  Job for anima-link.service failed.\n").as_deref(),
            Some("Job for anima-link.service failed.")
        );
    }
}
