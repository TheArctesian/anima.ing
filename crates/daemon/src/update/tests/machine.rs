//! A machine that the tests drive: a daemon unit with `Restart=always`, `RestartSec=10` and no
//! start limit, as the unit that U6 ships, whose program does what its file says at each start.

use std::path::PathBuf;

use crate::update::layout::Layout;
use crate::update::machine::{LOOK, Machine};

const _: () = assert!(LOOK.as_millis() == 200);
use crate::update::trial::{Mark, View};
use crate::update::watch::MARK_FILE;

const RESTART_MS: u64 = 10_000;
const LOOK_MS: u64 = 200;

pub struct TestMachine {
    current: PathBuf,
    check: PathBuf,
    /// The place of the temporary file of a write of the state of the second unit.
    next_state: PathBuf,
    pub now_ms: u64,
    pub boot: String,
    invocations: u32,
    pub view: View,
    restart_at: Option<u64>,
    /// A person stops the daemon after this many looks.
    pub stop_after: Option<u32>,
    /// systemd puts the unit in `failed` at this start (a start limit that it reached).
    pub fails_at_start: Option<u32>,
    pub looks: u32,
    pub restarts: u32,
    /// The power goes after this many looks: the second unit ends where it is.
    pub power_lost_after: Option<u32>,
    /// The state of the second unit stops writing after this many looks, as on a full disk.
    pub disk_full_after: Option<u32>,
}

/// The panic of a loss of power in a test.
pub const POWER_LOST: &str = "the power of the test machine went";

impl TestMachine {
    /// A machine whose daemon runs `invocation 1` and passed its check already.
    pub fn new(layout: &Layout) -> Self {
        let mut machine = Self {
            current: layout.current(),
            check: layout.check.clone(),
            next_state: layout.own.join("state.json.next"),
            now_ms: 30_000,
            boot: "boot-1".to_owned(),
            invocations: 0,
            view: View::default(),
            restart_at: None,
            stop_after: None,
            fails_at_start: None,
            looks: 0,
            restarts: 0,
            power_lost_after: None,
            disk_full_after: None,
        };
        machine.start();
        machine
    }

    /// The write of the state fails from now on: a folder that is not empty holds the name of its
    /// temporary file, which a write must remove first.
    pub fn fill_disk(&self) {
        std::fs::create_dir_all(self.next_state.join("full")).unwrap();
    }

    /// The write of the state works again.
    pub fn free_disk(&self) {
        std::fs::remove_dir_all(&self.next_state).unwrap();
    }

    pub fn invocation(number: u32) -> String {
        format!("{number:032x}")
    }

    fn start(&mut self) {
        self.invocations += 1;
        let invocation = Self::invocation(self.invocations);
        let text = std::fs::read_to_string(&self.current).unwrap_or_default();
        let (behaviour, version) = text.trim().split_once(' ').unwrap_or(("crash", "0.0.0"));
        if self.fails_at_start == Some(self.invocations) {
            self.set(&invocation, ("failed", "failed"));
            return;
        }
        match behaviour {
            "good" => {
                self.set(&invocation, ("active", "running"));
                let mark = Mark {
                    version: version.parse().unwrap(),
                    invocation,
                };
                std::fs::write(self.check.join(MARK_FILE), mark.text()).unwrap();
            }
            "silent" => self.set(&invocation, ("active", "running")),
            _ => {
                self.set(&invocation, ("activating", "auto-restart"));
                self.restart_at = Some(self.now_ms + RESTART_MS);
            }
        }
    }

    fn set(&mut self, invocation: &str, (active, sub): (&str, &str)) {
        self.view = View {
            invocation: invocation.to_owned(),
            active: active.to_owned(),
            sub: sub.to_owned(),
            result: "success".to_owned(),
        };
    }

    /// A start of the machine: a new boot, and the daemon not started yet.
    pub fn reboot(&mut self) {
        self.boot = format!("boot-{}", self.invocations + 2);
        self.now_ms = 20_000;
        self.set("", ("inactive", "dead"));
        // The daemon unit starts after the second unit is ready (`Before=`).
        self.restart_at = Some(self.now_ms + 500);
    }
}

impl Machine for TestMachine {
    fn show(&mut self) -> View {
        self.view.clone()
    }

    fn restart(&mut self) {
        self.restarts += 1;
        self.restart_at = None;
        self.start();
    }

    fn shutting_down(&mut self) -> bool {
        false
    }

    fn clock(&mut self) -> (u64, String) {
        (self.now_ms, self.boot.clone())
    }

    fn wall(&mut self) -> i64 {
        i64::try_from(self.now_ms / 1000).unwrap_or(0) + 1_800_000_000
    }

    fn pause(&mut self) {
        self.now_ms += LOOK_MS;
        self.looks += 1;
        if self.power_lost_after == Some(self.looks) {
            self.power_lost_after = None;
            std::panic::panic_any(POWER_LOST);
        }
        if self.disk_full_after == Some(self.looks) {
            self.fill_disk();
        }
        if self.stop_after == Some(self.looks) {
            self.restart_at = None;
            let invocation = self.view.invocation.clone();
            self.set(&invocation, ("inactive", "dead"));
            return;
        }
        if self.restart_at.is_some_and(|at| self.now_ms >= at) {
            self.restart_at = None;
            self.start();
        }
    }

    fn ready(&mut self) {}
}
