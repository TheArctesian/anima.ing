use crate::{Error, Result};
use std::{
    io::Read as _,
    os::unix::process::CommandExt as _,
    process::{Child, Command, ExitStatus, Stdio},
    time::{Duration, Instant},
};

/// Most of the stderr of one failed command that reaches the journal.
const DIAGNOSTIC_LIMIT: usize = 8 * 1024;
const MAX_BYTES: u64 = 4 * 1024 * 1024;
const USUAL_LIMIT: Duration = Duration::from_secs(120);
const KILL_GRACE: Duration = Duration::from_millis(500);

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

/// What to do with a command that outlives its limit and its kill, for example in a stuck drive.
#[derive(Clone, Copy)]
enum Stuck {
    /// Wait for it for as long as it takes, because it may still write to a drive.
    Await,
    /// Leave it behind. Only for a command that reads.
    Leave,
}

trait Process {
    fn poll(&mut self) -> std::io::Result<Option<ExitStatus>>;
    fn kill_group(&mut self);
    fn reap(&mut self);
}

impl Process for Child {
    fn poll(&mut self) -> std::io::Result<Option<ExitStatus>> {
        self.try_wait()
    }

    fn kill_group(&mut self) {
        if let Some(pid) = rustix::process::Pid::from_raw(i32::try_from(self.id()).unwrap_or(0)) {
            let _ = rustix::process::kill_process_group(pid, rustix::process::Signal::KILL);
        }
        let _ = self.kill();
    }

    fn reap(&mut self) {
        let _ = self.wait();
    }
}

/// The exit status, or `None` after the command passed its time limit and its group was killed.
fn wait(child: &mut impl Process, limit: Duration, stuck: Stuck) -> Result<Option<ExitStatus>> {
    if let Some(status) = ended_within(child, limit)? {
        return Ok(Some(status));
    }
    child.kill_group();
    match stuck {
        Stuck::Await => child.reap(),
        Stuck::Leave => {
            ended_within(child, KILL_GRACE)?;
        }
    }
    Ok(None)
}

fn ended_within(child: &mut impl Process, limit: Duration) -> Result<Option<ExitStatus>> {
    let deadline = Instant::now() + limit;
    loop {
        if let Some(status) = child.poll()? {
            return Ok(Some(status));
        }
        if Instant::now() >= deadline {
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

/// The name of the running program, which starts each journal line of a failed command.
fn caller() -> String {
    std::env::current_exe()
        .ok()
        .and_then(|path| Some(path.file_name()?.to_string_lossy().into_owned()))
        .unwrap_or_else(|| "anima-os".to_owned())
}

fn report(program: &str, outcome: &str, diagnostics: Option<std::thread::JoinHandle<Vec<u8>>>) {
    let bytes = diagnostics
        .and_then(|reader| reader.join().ok())
        .unwrap_or_default();
    eprintln!("{}: {program} {outcome}\n{}", caller(), excerpt(&bytes));
}

/// # Errors
/// The command does not start, passes 120 seconds, or fails.
pub fn run(program: &'static str, arguments: &[&str]) -> Result<()> {
    run_within(program, arguments, USUAL_LIMIT)
}

/// # Errors
/// The command does not start, passes `limit`, or fails.
pub fn run_within(program: &'static str, arguments: &[&str], limit: Duration) -> Result<()> {
    let (status, _) = execute(
        program,
        arguments,
        &Handling {
            capture: false,
            ..Handling::within(limit)
        },
    )?;
    succeeded(program, status)
}

/// # Errors
/// The command does not start, passes 120 seconds, fails, or writes more than 4 MiB.
pub fn capture(program: &'static str, arguments: &[&str]) -> Result<Vec<u8>> {
    let (status, bytes) = execute(program, arguments, &Handling::within(USUAL_LIMIT))?;
    succeeded(program, status)?;
    Ok(bytes)
}

fn succeeded(program: &'static str, status: ExitStatus) -> Result<()> {
    if status.success() {
        Ok(())
    } else {
        Err(Error::Command(program))
    }
}

/// Run a read whose exit code is part of its answer, and keep its diagnostics out of the
/// journal: they can name a drive. It returns soon after `limit` even when the command is stuck in
/// a drive and cannot be killed, so it is only for commands that read.
///
/// # Errors
/// The command does not start, passes `limit`, ends without an exit code, or writes more than
/// 4 MiB.
pub fn observe(
    program: &'static str,
    arguments: &[&str],
    limit: Duration,
) -> Result<(u8, Vec<u8>)> {
    if limit.is_zero() {
        return Err(Error::CommandTimeout(program));
    }
    let handling = Handling {
        quiet: true,
        stuck: Stuck::Leave,
        ..Handling::within(limit)
    };
    let (status, bytes) = execute(program, arguments, &handling)?;
    Ok((code(program, status)?, bytes))
}

/// smartctl returns a bit mask, including when a drive reports a fault.
/// Preserve the report without relaxing the exit checks on other tools.
///
/// # Errors
/// smartctl does not start, passes two seconds, or ends without an exit code.
pub fn smart_health(path: &str) -> Result<(u8, Vec<u8>)> {
    let args: &[&str] = if path.starts_with("/dev/nvme") {
        &["-j", "-H", path]
    } else {
        &["-j", "-H", "-n", "standby", path]
    };
    let (status, bytes) = execute("smartctl", args, &Handling::within(Duration::from_secs(2)))?;
    Ok((code("smartctl", status)?, bytes))
}

fn code(program: &'static str, status: ExitStatus) -> Result<u8> {
    status
        .code()
        .and_then(|n| u8::try_from(n).ok())
        .ok_or(Error::Command(program))
}

struct Handling {
    capture: bool,
    quiet: bool,
    limit: Duration,
    stuck: Stuck,
}

impl Handling {
    fn within(limit: Duration) -> Self {
        Self {
            capture: true,
            quiet: false,
            limit,
            stuck: Stuck::Await,
        }
    }
}

/// A command in its own process group, with nothing of this environment but the tool path.
fn prepared(program: &'static str, arguments: &[&str]) -> Result<Command> {
    let path = std::env::var_os("PATH").ok_or(Error::Command(program))?;
    let mut command = Command::new(program);
    command
        .args(arguments)
        .env_clear()
        .env("PATH", path)
        .env("LANG", "C")
        .env("HOME", "/root")
        .process_group(0);
    Ok(command)
}

fn execute(
    program: &'static str,
    arguments: &[&str],
    handling: &Handling,
) -> Result<(ExitStatus, Vec<u8>)> {
    let piped = |wanted| {
        if wanted {
            Stdio::piped()
        } else {
            Stdio::null()
        }
    };
    let mut child = prepared(program, arguments)?
        .stdin(Stdio::null())
        .stdout(piped(handling.capture))
        .stderr(piped(!handling.quiet))
        .spawn()?;
    let reader = child.stdout.take().map(|stdout| {
        std::thread::spawn(move || {
            let mut bytes = Vec::new();
            stdout
                .take(MAX_BYTES + 1)
                .read_to_end(&mut bytes)
                .map(|_| bytes)
        })
    });
    let diagnostics = child
        .stderr
        .take()
        .map(|stderr| std::thread::spawn(|| keep_tail(stderr)));
    let Some(status) = wait(&mut child, handling.limit, handling.stuck)? else {
        if !handling.quiet {
            report(program, "timed out", diagnostics);
        }
        return Err(Error::CommandTimeout(program));
    };
    if !status.success() && !handling.quiet {
        report(program, &status.to_string(), diagnostics);
    }
    let bytes = match reader {
        Some(reader) => reader.join().map_err(|_| Error::Command(program))??,
        None => Vec::new(),
    };
    if bytes.len() as u64 > MAX_BYTES {
        return Err(Error::Command(program));
    }
    Ok((status, bytes))
}

pub mod running;
#[cfg(test)]
mod tests;
