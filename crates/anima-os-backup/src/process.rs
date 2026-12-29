//! Run restic with a cleared environment, a time limit, bounded output and a way to cancel.
use std::{
    ffi::OsString,
    io::{self, BufRead as _, BufReader, Read},
    os::unix::process::CommandExt as _,
    path::Path,
    process::{Child, Command, Stdio},
    sync::{
        atomic::{AtomicBool, Ordering},
        mpsc::{self, Receiver, RecvTimeoutError, SyncSender},
    },
    thread,
    time::{Duration, Instant},
};

use rustix::process::{Pid, Signal, kill_process_group};

const TICK: Duration = Duration::from_millis(50);
const ERROR_LINE: usize = 64 * 1024;
/// restic hands on the error text of the system here. It has no exit status of its own for this.
const NO_SPACE: &[u8] = b"no space left on device";

pub(crate) struct Invocation<'a> {
    pub program: &'a Path,
    pub arguments: Vec<OsString>,
    pub environment: Vec<(&'static str, OsString)>,
    pub limit: Duration,
    /// The time between the interrupt, which lets restic remove its lock at the place, and the kill.
    pub grace: Duration,
    pub line_limit: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Stopped {
    Cancelled,
    TimeLimit,
    TooMuchOutput,
}

#[derive(Debug)]
pub(crate) struct Ended {
    pub status: Option<i32>,
    pub stopped: Option<Stopped>,
    pub complaints: Complaints,
}

/// What restic wrote to its error stream, without its text.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Complaints {
    pub errors: u64,
    pub no_space: bool,
}

pub(crate) fn run(
    invocation: Invocation<'_>,
    cancel: &AtomicBool,
    on_line: &mut dyn FnMut(&[u8]),
) -> io::Result<Ended> {
    let mut child = Command::new(invocation.program)
        .args(invocation.arguments)
        .env_clear()
        .envs(invocation.environment)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .process_group(0)
        .spawn()?;
    let (Some(output), Some(errors)) = (child.stdout.take(), child.stderr.take()) else {
        return Err(io::Error::other("The copy program has no output."));
    };
    let (sender, lines) = mpsc::sync_channel(64);
    let line_limit = invocation.line_limit;
    let reader = thread::spawn(move || read_lines(output, line_limit, &sender));
    let complaints = thread::spawn(move || read_complaints(errors));

    let mut stop = Stop::new(&child, (invocation.limit, invocation.grace));
    follow(&lines, &mut stop, cancel, on_line);
    let status = loop {
        if let Some(status) = child.try_wait()? {
            break status;
        }
        stop.advance(cancel);
        thread::sleep(TICK);
    };
    let lost = |_| io::Error::other("A reader of the copy program failed.");
    reader.join().map_err(lost)?;
    Ok(Ended {
        status: status.code(),
        stopped: stop.why,
        complaints: complaints.join().map_err(lost)?,
    })
}

enum Line {
    Text(Vec<u8>),
    TooLong,
}

fn follow(
    lines: &Receiver<Line>,
    stop: &mut Stop,
    cancel: &AtomicBool,
    on_line: &mut dyn FnMut(&[u8]),
) {
    loop {
        match lines.recv_timeout(TICK) {
            Ok(Line::Text(line)) => on_line(&line),
            Ok(Line::TooLong) => stop.begin(Stopped::TooMuchOutput),
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => return,
        }
        stop.advance(cancel);
    }
}

fn read_lines(output: impl Read, limit: usize, sender: &SyncSender<Line>) {
    let mut output = BufReader::new(output);
    loop {
        let mut line = Vec::new();
        let read = output
            .by_ref()
            .take(limit as u64 + 1)
            .read_until(b'\n', &mut line);
        if !matches!(read, Ok(count) if count > 0) {
            return;
        }
        if line.len() > limit {
            // The receiver is gone only when the run already ended.
            let _ = sender.send(Line::TooLong);
            return;
        }
        if sender.send(Line::Text(line)).is_err() {
            return;
        }
    }
}

/// Reads to the end in bounded pieces, so that a full pipe never blocks restic.
fn read_complaints(errors: impl Read) -> Complaints {
    let mut errors = BufReader::new(errors);
    let mut found = Complaints::default();
    let mut line = Vec::new();
    loop {
        line.clear();
        let read = errors
            .by_ref()
            .take(ERROR_LINE as u64)
            .read_until(b'\n', &mut line);
        if !matches!(read, Ok(count) if count > 0) {
            return found;
        }
        found.errors += u64::from(crate::report::is_error(&line));
        found.no_space |= line
            .windows(NO_SPACE.len())
            .any(|window| window.eq_ignore_ascii_case(NO_SPACE));
    }
}

struct Stop {
    group: Option<Pid>,
    deadline: Instant,
    grace: Duration,
    kill_at: Option<Instant>,
    why: Option<Stopped>,
}

impl Stop {
    fn new(child: &Child, (limit, grace): (Duration, Duration)) -> Self {
        Self {
            group: i32::try_from(child.id()).ok().and_then(Pid::from_raw),
            deadline: Instant::now() + limit,
            grace,
            kill_at: None,
            why: None,
        }
    }

    fn advance(&mut self, cancel: &AtomicBool) {
        let now = Instant::now();
        if self.kill_at.is_some_and(|at| now >= at) {
            self.signal(Signal::KILL);
        } else if cancel.load(Ordering::Relaxed) {
            self.begin(Stopped::Cancelled);
        } else if now >= self.deadline {
            self.begin(Stopped::TimeLimit);
        }
    }

    fn begin(&mut self, why: Stopped) {
        if self.why.is_none() {
            self.why = Some(why);
            self.kill_at = Some(Instant::now() + self.grace);
            self.signal(Signal::INT);
        }
    }

    fn signal(&self, signal: Signal) {
        if let Some(group) = self.group {
            // The group is gone when restic ended by itself in this moment.
            let _ = kill_process_group(group, signal);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_program_that_ignores_the_interrupt_is_killed_with_its_children() {
        let script = "trap '' INT; /bin/sleep 60 & while :; do /bin/sleep 1; done";
        let invocation = Invocation {
            program: Path::new("/bin/sh"),
            arguments: vec!["-c".into(), script.into()],
            environment: vec![],
            limit: Duration::from_millis(200),
            grace: Duration::from_millis(200),
            line_limit: 100,
        };
        let started = Instant::now();
        let ended = run(invocation, &AtomicBool::new(false), &mut |_| ()).unwrap();
        assert_eq!(ended.stopped, Some(Stopped::TimeLimit));
        assert_eq!(ended.status, None);
        assert!(started.elapsed() < Duration::from_secs(10));
    }
}
