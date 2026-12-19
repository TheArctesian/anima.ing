//! A systemd that runs nothing: it keeps the state of the daemon unit, gives a new invocation at
//! each start, and plays the new daemon as the test asks. A good new daemon writes its mark as a
//! daemon with the update function does after the first push that the hub accepts.

use std::io;
use std::path::PathBuf;

use crate::bootstrap::layout::{DAEMON_UNIT, Paths};
use crate::bootstrap::legacy;
use crate::bootstrap::machine::{Machine, PAUSE, Shown};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NewDaemon {
    /// Writes its mark at the first look of the check.
    Good,
    /// Exits at once at each start; `Restart=` starts it again.
    Crashes,
    /// Runs and never passes its check.
    Silent,
}

pub struct Fake {
    pub paths: Paths,
    pub new_daemon: NewDaemon,
    pub version: String,
    pub calls: Vec<String>,
    /// The program that the running daemon unit started, `None` when it is stopped.
    pub running: Option<String>,
    pub restarts: u32,
    pub starts: u32,
    pub now_ms: u64,
    /// `systemctl` answers each call with a failure from this call on (by its words).
    pub fails: Option<&'static str>,
    /// Whether the daemon unit is enabled (`systemctl is-enabled`).
    pub enabled: bool,
    /// The drop-in files that systemd loaded for the daemon unit.
    pub drop_ins: Vec<PathBuf>,
    /// A file of the unit changed on the disk since systemd loaded it (`NeedDaemonReload=yes`).
    pub needs_reload: bool,
}

impl Fake {
    pub fn new(paths: &Paths, new_daemon: NewDaemon) -> Self {
        Self {
            paths: paths.clone(),
            new_daemon,
            version: super::VERSION.to_owned(),
            calls: Vec::new(),
            running: Some("/usr/local/bin/anima-daemon".to_owned()),
            restarts: 0,
            starts: 0,
            now_ms: 1_000,
            fails: None,
            enabled: true,
            drop_ins: Vec::new(),
            needs_reload: false,
        }
    }

    fn invocation(&self) -> String {
        format!("{:032x}", u128::from(self.starts) + 0xabc0)
    }

    /// The program of the daemon unit file as it is now on the disk.
    fn unit_program(&self) -> Option<String> {
        let text = std::fs::read_to_string(self.paths.unit(DAEMON_UNIT)).ok()?;
        let exec = legacy::read_unit(&text).exec?;
        legacy::words(exec.first()?)?.into_iter().next()
    }

    fn is_new(&self) -> bool {
        self.running.as_deref() == Some(self.paths.current().to_str().unwrap_or_default())
    }
}

impl Machine for Fake {
    fn systemctl(&mut self, args: &[&str]) -> io::Result<bool> {
        let call = args.join(" ");
        self.calls.push(call.clone());
        if self.fails.is_some_and(|words| call.contains(words)) {
            return Ok(false);
        }
        match args {
            ["is-enabled", DAEMON_UNIT] => return Ok(self.enabled),
            ["enable", DAEMON_UNIT, ..] => self.enabled = true,
            ["disable", DAEMON_UNIT] => self.enabled = false,
            ["stop", DAEMON_UNIT] => self.running = None,
            ["start", DAEMON_UNIT] => {
                self.running = self.unit_program();
                self.starts += 1;
                self.restarts = 0;
            }
            _ => {}
        }
        Ok(true)
    }

    fn show(&mut self, unit: &str) -> io::Result<Shown> {
        assert_eq!(unit, DAEMON_UNIT);
        let fragment = if self.paths.unit(DAEMON_UNIT).exists() {
            self.paths.unit(DAEMON_UNIT).display().to_string()
        } else {
            String::new()
        };
        let mut state = if self.running.is_some() {
            "active"
        } else {
            "inactive"
        };
        if self.is_new() {
            match self.new_daemon {
                NewDaemon::Good => {
                    let mark = format!("{} {}\n", self.version, self.invocation());
                    std::fs::create_dir_all(self.paths.home.join("check"))?;
                    std::fs::write(self.paths.mark(), mark)?;
                }
                NewDaemon::Crashes => {
                    self.restarts += 1;
                    state = "activating";
                }
                NewDaemon::Silent => {}
            }
        }
        Ok(Shown {
            state: state.to_owned(),
            invocation: self.invocation(),
            restarts: self.restarts,
            fragment,
            drop_ins: self.drop_ins.clone(),
            needs_reload: self.needs_reload,
        })
    }

    fn now_ms(&mut self) -> u64 {
        self.now_ms
    }

    fn pause(&mut self) {
        self.now_ms += u64::try_from(PAUSE.as_millis()).unwrap_or(u64::MAX);
    }
}
