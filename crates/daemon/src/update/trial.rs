//! The check of a new daemon and the decision to keep it or to roll it back (ROL-029, ROL-030,
//! OD-ROL-25 decided by R-899). Pure: the time, the start of the machine and the state of the daemon
//! unit are parameters, so a test runs each case of the U3 record with no systemd and no clock.
//!
//! The decision reads only what systemd says of the daemon unit and the state of the second unit,
//! never the new version. Each start of the daemon unit that ends with no good check is a failed
//! start; 3 failed starts, a unit that systemd put in `failed`, or 3 minutes of check with no good
//! check roll the new version back. The minutes are counted while the machine runs and are added
//! across a restart of the machine. A stop by a person leaves the daemon stopped with the previous
//! version, and is not a try (OD-ROL-25: A).

use release_record::Version;
use serde::{Deserialize, Serialize};

/// The failed starts that roll a new version back (ROL-030).
pub const FAILED_STARTS: u32 = 3;
/// The time of a check with no good check that rolls a new version back (ROL-030), in ms.
pub const CHECK_MS: u64 = 180_000;
/// How long the daemon unit stays stopped, while the machine runs on, before the stop is taken
/// for a stop by a person (measured in U3).
pub const PERSON_QUIET_MS: u64 = 2_000;
/// The longest check mark: a version, a space, 32 hexadecimal digits and a line break.
pub const MAX_MARK_BYTES: usize = 128;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Phase {
    /// The request was taken and checked; the rename may not have run yet.
    Replacing,
    /// The new program is in place; the second unit watches its starts.
    Checking,
    /// The previous program is back in place; it waits for its start.
    RolledBack,
    Done,
}

/// Why the second unit replaces the program.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    /// A higher version (ROL-041).
    Update,
    /// The hub told the previous version (ROL-031): the result is `rolled_back` with `asked`.
    Rollback,
}

/// Why a new version was rolled back (K8 Section 8.1).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Ending {
    StartFailed,
    NoCheck,
}

/// What the check decided.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Verdict {
    /// The new daemon passed its check: keep it.
    Passed,
    /// Put the previous version back and start it.
    RollBack(Ending),
    /// A person stopped the daemon: put the previous version back and leave it stopped. It is
    /// not a try (R-899).
    LeftStopped,
}

/// What systemd says of the daemon unit (`systemctl show`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct View {
    pub invocation: String,
    pub active: String,
    pub sub: String,
    pub result: String,
}

impl View {
    /// The four properties of the lines `Name=value` of `systemctl show`; other lines are left.
    #[must_use]
    pub fn parse(text: &str) -> Self {
        let mut view = Self::default();
        for (name, value) in text.lines().filter_map(|line| line.split_once('=')) {
            let field = match name {
                "InvocationID" => &mut view.invocation,
                "ActiveState" => &mut view.active,
                "SubState" => &mut view.sub,
                "Result" => &mut view.result,
                _ => continue,
            };
            value.clone_into(field);
        }
        view
    }

    #[must_use]
    pub fn is_active(&self) -> bool {
        self.active == "active"
    }

    /// The start ended: systemd waits to start it again, gave up, or it is stopped.
    fn has_ended(&self) -> bool {
        matches!(self.sub.as_str(), "auto-restart" | "failed" | "dead")
            || matches!(self.active.as_str(), "failed" | "inactive")
    }

    #[must_use]
    pub fn is_stopped(&self) -> bool {
        self.active == "inactive" && self.sub == "dead"
    }
}

/// The mark that a daemon writes after its own check: its version and its `INVOCATION_ID`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Mark {
    pub version: Version,
    pub invocation: String,
}

impl Mark {
    /// The text of the mark file.
    #[must_use]
    pub fn text(&self) -> String {
        format!("{} {}\n", self.version, self.invocation)
    }

    /// The mark in `raw`, or `None` for each text that is not exactly one mark.
    #[must_use]
    pub fn parse(raw: &[u8]) -> Option<Self> {
        if raw.len() > MAX_MARK_BYTES {
            return None;
        }
        let text = std::str::from_utf8(raw).ok()?;
        let (version, invocation) = text.strip_suffix('\n')?.split_once(' ')?;
        let version = version.parse().ok()?;
        is_invocation(invocation).then(|| Self {
            version,
            invocation: invocation.to_owned(),
        })
    }
}

/// 32 lower-case hexadecimal digits, the form of an `INVOCATION_ID` of systemd.
#[must_use]
pub fn is_invocation(text: &str) -> bool {
    text.len() == 32
        && text
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
}

/// The moment of one look: the time on the boot clock, the identifier of this start of the
/// machine, and whether the machine is shutting down.
#[derive(Clone, Copy, Debug)]
pub struct Moment<'a> {
    pub now_ms: u64,
    pub boot: &'a str,
    pub shutting_down: bool,
}

/// The state of one replacement, which the second unit keeps on disk at each change.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Trial {
    pub phase: Phase,
    pub kind: Kind,
    /// The version in its check.
    pub version: Version,
    /// The version that was installed before: a rollback puts it back.
    pub left: Version,
    /// The `again` of the request: the try counts from 0 (ROL-032).
    #[serde(default)]
    pub again: bool,
    /// The SHA-256 of the checked file, so a replacement that a stop cut short is done once.
    #[serde(default)]
    pub sha256: String,
    pub starts: u32,
    pub failed: u32,
    /// The time of the check while the machine ran, in ms.
    pub elapsed_ms: u64,
    /// The newest `InvocationID` seen, and whether that start ended.
    pub invocation: String,
    pub ended: bool,
    pub boot: String,
    pub tick_ms: u64,
    /// Why the new version was rolled back; `None` in `RolledBack` after a stop by a person.
    #[serde(default)]
    pub ending: Option<Ending>,
    /// A start was seen by this process; a stop before that is the start of the machine.
    #[serde(skip)]
    seen: bool,
    #[serde(skip)]
    quiet_since_ms: Option<u64>,
}

impl Trial {
    /// A trial of `version` over `left`, while the daemon unit runs `invocation`.
    #[must_use]
    pub fn begin(
        kind: Kind,
        (version, left): (Version, Version),
        invocation: &str,
        at: Moment<'_>,
    ) -> Self {
        Self {
            phase: Phase::Replacing,
            kind,
            version,
            left,
            again: false,
            sha256: String::new(),
            starts: 0,
            failed: 0,
            elapsed_ms: 0,
            invocation: invocation.to_owned(),
            ended: true,
            boot: at.boot.to_owned(),
            tick_ms: at.now_ms,
            ending: None,
            seen: false,
            quiet_since_ms: None,
        }
    }

    /// Adds the time since the last look, only within one start of the machine.
    pub fn tick(&mut self, at: Moment<'_>) {
        if self.boot == at.boot {
            self.elapsed_ms = self
                .elapsed_ms
                .saturating_add(at.now_ms.saturating_sub(self.tick_ms));
        } else {
            at.boot.clone_into(&mut self.boot);
        }
        self.tick_ms = at.now_ms;
    }

    /// Counts a new start and a start that ended with no good check. True when a count changed.
    pub fn observe(&mut self, view: &View) -> bool {
        let mut changed = false;
        if !view.invocation.is_empty() && view.invocation != self.invocation {
            if !self.ended {
                self.failed += 1;
            }
            view.invocation.clone_into(&mut self.invocation);
            self.starts += 1;
            self.ended = false;
            self.seen = true;
            changed = true;
        }
        if !view.invocation.is_empty() && !self.ended && view.has_ended() {
            self.ended = true;
            self.failed += 1;
            changed = true;
        }
        changed
    }

    /// The limit that is already reached, as at a start of the second unit after a restart.
    #[must_use]
    pub const fn over(&self) -> Option<Ending> {
        if self.failed >= FAILED_STARTS {
            Some(Ending::StartFailed)
        } else if self.elapsed_ms >= CHECK_MS {
            Some(Ending::NoCheck)
        } else {
            None
        }
    }

    /// One look at the daemon unit and its mark: the counts change, and the verdict when there is one.
    pub fn step(&mut self, view: &View, mark: Option<&Mark>, at: Moment<'_>) -> Option<Verdict> {
        self.tick(at);
        self.observe(view);
        let person = view.is_stopped() && self.seen && !at.shutting_down;
        self.quiet_since_ms = if person {
            Some(self.quiet_since_ms.unwrap_or(at.now_ms))
        } else {
            None
        };
        let good = mark
            .is_some_and(|mark| mark.version == self.version && mark.invocation == self.invocation);
        if !self.ended && good && view.is_active() {
            return Some(Verdict::Passed);
        }
        if view.active == "failed" {
            return Some(Verdict::RollBack(Ending::StartFailed));
        }
        if self.failed >= FAILED_STARTS {
            return Some(Verdict::RollBack(Ending::StartFailed));
        }
        if self
            .quiet_since_ms
            .is_some_and(|since| at.now_ms.saturating_sub(since) >= PERSON_QUIET_MS)
        {
            return Some(Verdict::LeftStopped);
        }
        (self.elapsed_ms >= CHECK_MS).then_some(Verdict::RollBack(Ending::NoCheck))
    }
}
