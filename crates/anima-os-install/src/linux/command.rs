use super::{Error, Result};
use std::{
    io::Read as _,
    os::unix::process::CommandExt as _,
    process::{Child, Command, ExitStatus, Stdio},
    time::{Duration, Instant},
};

/// Most of the stderr of one failed command that reaches the journal.
const DIAGNOSTIC_LIMIT: usize = 8 * 1024;

/// The journal reads the stderr of this program. Tool output can carry only
/// paths and device names; a line that looks like a password hash is dropped (LOG-007).
fn excerpt(bytes: &[u8]) -> String {
    let tail = &bytes[bytes.len().saturating_sub(DIAGNOSTIC_LIMIT)..];
    String::from_utf8_lossy(tail)
        .lines()
        .map(|line| {
            if line.contains("$y$") || line.contains("$6$") || line.contains("$5$") {
                "[line withheld]".to_owned()
            } else {
                line.chars().filter(|c| !c.is_control()).collect()
            }
        })
        .collect::<Vec<String>>()
        .join("\n")
}

/// The exit status, or `None` after the command passed its time limit and its group was killed.
fn wait(child: &mut Child, program: &str) -> Result<Option<ExitStatus>> {
    let deadline = Instant::now()
        + Duration::from_secs(match program {
            "nixos-install" => 3600,
            "smartctl" => 2,
            _ => 120,
        });
    loop {
        if let Some(status) = child.try_wait()? {
            return Ok(Some(status));
        }
        if Instant::now() >= deadline {
            if let Some(pid) =
                rustix::process::Pid::from_raw(i32::try_from(child.id()).unwrap_or(0))
            {
                let _ = rustix::process::kill_process_group(pid, rustix::process::Signal::KILL);
            }
            let _ = child.kill();
            let _ = child.wait();
            return Ok(None);
        }
        std::thread::sleep(Duration::from_millis(20));
    }
}

fn keep_tail(mut stderr: impl std::io::Read) -> Vec<u8> {
    let mut kept = Vec::new();
    let mut chunk = [0_u8; 4096];
    while let Ok(count) = stderr.read(&mut chunk) {
        if count == 0 {
            break;
        }
        kept.extend_from_slice(&chunk[..count]);
        if kept.len() > 2 * DIAGNOSTIC_LIMIT {
            kept.drain(..kept.len() - DIAGNOSTIC_LIMIT);
        }
    }
    kept
}

fn report(program: &str, outcome: &str, diagnostics: Option<std::thread::JoinHandle<Vec<u8>>>) {
    let bytes = diagnostics
        .and_then(|reader| reader.join().ok())
        .unwrap_or_default();
    eprintln!("anima-os-install: {program} {outcome}\n{}", excerpt(&bytes));
}

pub fn run(program: &'static str, arguments: &[&str]) -> Result<()> {
    checked(program, arguments, false).map(drop)
}

pub fn capture(program: &'static str, arguments: &[&str]) -> Result<Vec<u8>> {
    checked(program, arguments, true)
}

fn checked(program: &'static str, arguments: &[&str], capture: bool) -> Result<Vec<u8>> {
    let (status, bytes) = execute(program, arguments, capture)?;
    if !status.success() {
        return Err(Error::Command(program));
    }
    Ok(bytes)
}

/// smartctl returns a bit mask, including when a drive reports a fault.
/// Preserve the report without relaxing the exit checks on other tools.
pub fn smart_health(path: &str) -> Result<(u8, Vec<u8>)> {
    let args: &[&str] = if path.starts_with("/dev/nvme") {
        &["-j", "-H", path]
    } else {
        &["-j", "-H", "-n", "standby", path]
    };
    let (status, bytes) = execute("smartctl", args, true)?;
    let mask = status
        .code()
        .and_then(|n| u8::try_from(n).ok())
        .ok_or(Error::Command("smartctl"))?;
    Ok((mask, bytes))
}

fn execute(
    program: &'static str,
    arguments: &[&str],
    capture: bool,
) -> Result<(ExitStatus, Vec<u8>)> {
    let path = std::env::var_os("PATH").ok_or(Error::Command(program))?;
    let mut child = Command::new(program)
        .args(arguments)
        .env_clear()
        .env("PATH", path)
        .env("LANG", "C")
        .env("HOME", "/root")
        .stdin(Stdio::null())
        .stdout(if capture {
            Stdio::piped()
        } else {
            Stdio::null()
        })
        .stderr(Stdio::piped())
        .process_group(0)
        .spawn()?;
    let reader = child.stdout.take().map(|stdout| {
        std::thread::spawn(move || {
            let mut bytes = Vec::new();
            stdout
                .take(4 * 1024 * 1024 + 1)
                .read_to_end(&mut bytes)
                .map(|_| bytes)
        })
    });
    let diagnostics = child
        .stderr
        .take()
        .map(|stderr| std::thread::spawn(|| keep_tail(stderr)));
    let Some(status) = wait(&mut child, program)? else {
        report(program, "timed out", diagnostics);
        return Err(Error::CommandTimeout(program));
    };
    if !status.success() {
        report(program, &status.to_string(), diagnostics);
    }
    let bytes = match reader {
        Some(reader) => reader.join().map_err(|_| Error::Command(program))??,
        None => Vec::new(),
    };
    if bytes.len() > 4 * 1024 * 1024 {
        return Err(Error::Command(program));
    }
    Ok((status, bytes))
}

#[cfg(test)]
mod tests {
    use super::{DIAGNOSTIC_LIMIT, excerpt};

    #[test]
    fn excerpt_keeps_the_end_and_is_bounded() {
        let mut bytes = vec![b'a'; 3 * DIAGNOSTIC_LIMIT];
        bytes.extend_from_slice(b"\nfinal error");
        let text = excerpt(&bytes);
        assert!(text.len() <= DIAGNOSTIC_LIMIT + 16);
        assert!(text.ends_with("final error"));
    }

    #[test]
    fn excerpt_withholds_password_hashes_and_control_characters() {
        let text = excerpt(b"bad hash $y$j9T$salt$value\n\x1b[31mred\x07\n");
        assert!(!text.contains("$y$"));
        assert!(text.contains("[line withheld]"));
        assert!(text.contains("[31mred") && !text.contains('\x1b'));
    }
}
