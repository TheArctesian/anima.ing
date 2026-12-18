//! What the bootstrap asks of systemd and of the clock, and the watch of the new daemon through
//! them: the only time that the bootstrap reads. A test gives its own [`Machine`].

use std::io;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use release_record::Version;

use super::check::{Check, Failure, Observation, Verdict};
use super::files;
use super::layout::DAEMON_UNIT;
use crate::update::trial::{MAX_MARK_BYTES, Mark};

const SYSTEMCTL: &str = "/usr/bin/systemctl";
/// The search path of `systemctl`: the caller's environment is not passed on.
const PATH: &str = "/usr/sbin:/usr/bin:/sbin:/bin";
/// The time between two looks at the daemon unit during the check.
pub const PAUSE: Duration = Duration::from_secs(2);

/// What `systemctl show` gives of one unit.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Shown {
    pub state: String,
    pub invocation: String,
    pub restarts: u32,
    /// The unit file that systemd loaded; empty when it has none.
    pub fragment: String,
    pub drop_ins: Vec<PathBuf>,
    /// A unit file or a drop-in file changed on the disk since systemd loaded them
    /// (`NeedDaemonReload=yes`), so the loaded state is not what the disk holds.
    pub needs_reload: bool,
}

pub trait Machine {
    /// Runs `systemctl` with `args`: `Ok(false)` for a failure exit.
    ///
    /// # Errors
    /// The I/O error when `systemctl` cannot start.
    fn systemctl(&mut self, args: &[&str]) -> io::Result<bool>;

    /// # Errors
    /// The I/O error when `systemctl show` cannot start or fails.
    fn show(&mut self, unit: &str) -> io::Result<Shown>;

    /// Milliseconds since a fixed moment of this run.
    fn now_ms(&mut self) -> u64;

    /// Waits [`PAUSE`].
    fn pause(&mut self);
}

/// The systemd of this machine.
pub struct Systemd {
    start: Instant,
}

impl Systemd {
    #[must_use]
    pub fn new() -> Self {
        Self {
            start: Instant::now(),
        }
    }
}

fn systemctl(args: &[&str]) -> Command {
    let mut command = Command::new(SYSTEMCTL);
    command
        .env_clear()
        .env("PATH", PATH)
        .arg("--no-ask-password")
        .args(args)
        .stdin(Stdio::null());
    command
}

impl Machine for Systemd {
    fn systemctl(&mut self, args: &[&str]) -> io::Result<bool> {
        let status = systemctl(args)
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()?;
        Ok(status.success())
    }

    fn show(&mut self, unit: &str) -> io::Result<Shown> {
        let properties = "--property=ActiveState,InvocationID,NRestarts,FragmentPath,DropInPaths,NeedDaemonReload";
        let output = systemctl(&["show", properties, unit])
            .stderr(Stdio::null())
            .output()?;
        if !output.status.success() {
            return Err(io::Error::other("systemctl show did not succeed"));
        }
        Ok(parse_show(&String::from_utf8_lossy(&output.stdout)))
    }

    fn now_ms(&mut self) -> u64 {
        u64::try_from(self.start.elapsed().as_millis()).unwrap_or(u64::MAX)
    }

    fn pause(&mut self) {
        std::thread::sleep(PAUSE);
    }
}

/// The properties of `systemctl show`, one `Name=value` on each line.
#[must_use]
pub fn parse_show(text: &str) -> Shown {
    let mut shown = Shown::default();
    for line in text.lines() {
        let Some((name, value)) = line.split_once('=') else {
            continue;
        };
        match name {
            "ActiveState" => value.clone_into(&mut shown.state),
            "InvocationID" => value.clone_into(&mut shown.invocation),
            "NRestarts" => shown.restarts = value.parse().unwrap_or(0),
            "FragmentPath" => value.clone_into(&mut shown.fragment),
            "DropInPaths" => {
                shown.drop_ins = value.split_whitespace().map(PathBuf::from).collect();
            }
            "NeedDaemonReload" => shown.needs_reload = value == "yes",
            _ => {}
        }
    }
    shown
}

/// Watches the new daemon of `version` through `machine` and its mark at `mark` until its check
/// ends; `None` when it passed.
///
/// # Errors
/// The error of a question to systemd.
pub fn watch(
    machine: &mut impl Machine,
    mark: &Path,
    version: Version,
) -> io::Result<Option<Failure>> {
    let mut check = Check::new(version, machine.now_ms());
    loop {
        let shown = machine.show(DAEMON_UNIT)?;
        let read = files::read_plain(mark, MAX_MARK_BYTES)
            .ok()
            .and_then(|bytes| Mark::parse(&bytes));
        let seen = Observation {
            state: &shown.state,
            invocation: &shown.invocation,
            restarts: shown.restarts,
            mark: read.as_ref(),
        };
        match check.observe(machine.now_ms(), seen) {
            Verdict::Waiting => machine.pause(),
            Verdict::Passed => return Ok(None),
            Verdict::Failed(failure) => return Ok(Some(failure)),
        }
    }
}
