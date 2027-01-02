//! Notice a lost or failing system drive soon after it happens, not at the next timed reading.
//!
//! Everything here is in the memory of the kernel: no drive is asked, so none wakes up, and nothing
//! is written. It runs on, because a unit that starts each minute writes a line to the journal.
mod look;
#[cfg(test)]
mod tests;

use std::{
    collections::BTreeMap,
    fs,
    path::Path,
    thread,
    time::{Duration, Instant, SystemTime},
};

use anima_os_disks::command;

use crate::{Result, saved};

const PAUSE: Duration = Duration::from_secs(60);
/// A drive with more errors every minute must not cause a reading every minute.
const BETWEEN_ERRORS: Duration = Duration::from_secs(3600);
/// A reading that was not saved is asked for again, this often and after this time.
const TRIES: u32 = 3;
const BETWEEN_TRIES: Duration = Duration::from_secs(600);
const READING: &str = "anima-drive-health.service";

/// What the kernel says of the members of the system.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Look {
    members: BTreeMap<u64, Member>,
    /// How many of them are still connected. The kernel keeps a lost drive as a working member.
    connected: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Member {
    works: bool,
    errors: u64,
}

impl Look {
    fn two_drives(&self) -> bool {
        self.members.len() > 1
    }

    fn whole(&self) -> bool {
        self.connected >= self.members.len() && self.members.values().all(|member| member.works)
    }

    fn same_places(&self, other: &Self) -> bool {
        self.connected == other.connected
            && self.members.len() == other.members.len()
            && self
                .members
                .iter()
                .zip(&other.members)
                .all(|(one, two)| one.0 == two.0 && one.1.works == two.1.works)
    }
}

/// A reading that was asked for. It is there when the saved file is a newer one than `before`.
struct Asked {
    before: Option<SystemTime>,
    tries: u32,
    at: Duration,
}

#[derive(Default)]
struct Watch {
    known: Option<Look>,
    errors_at: Option<Duration>,
    asked: Option<Asked>,
}

impl Watch {
    /// Whether to ask for a reading now. `saved` is the time of the saved one.
    fn wants(
        &mut self,
        look: &Look,
        now: Duration,
        saved: impl Fn() -> Option<SystemTime>,
    ) -> bool {
        if self.changed(look, now) {
            self.known = Some(look.clone());
            self.asked = Some(Asked {
                before: saved(),
                tries: 1,
                at: now,
            });
            return true;
        }
        self.failed(now, saved)
    }

    fn changed(&mut self, look: &Look, now: Duration) -> bool {
        let Some(known) = &self.known else {
            if look.two_drives() && !look.whole() {
                return true;
            }
            self.known = Some(look.clone());
            return false;
        };
        if !look.two_drives() && !known.two_drives() {
            return false;
        }
        if !look.same_places(known) {
            return true;
        }
        let soon = self
            .errors_at
            .is_some_and(|at| now.saturating_sub(at) < BETWEEN_ERRORS);
        if look == known || soon {
            return false;
        }
        self.errors_at = Some(now);
        true
    }

    fn failed(&mut self, now: Duration, saved: impl Fn() -> Option<SystemTime>) -> bool {
        let Some(asked) = &mut self.asked else {
            return false;
        };
        if now.saturating_sub(asked.at) < BETWEEN_TRIES {
            return false;
        }
        if asked.tries >= TRIES || saved() != asked.before {
            self.asked = None;
            return false;
        }
        asked.tries += 1;
        asked.at = now;
        true
    }
}

/// Look about once a minute, for as long as the system runs.
///
/// # Errors
/// The caller is not root.
pub fn watch_drives() -> Result<()> {
    crate::require_root("Watching the drives needs local root authority.")?;
    let begin = Instant::now();
    let mut watch = Watch::default();
    let mut system = None;
    loop {
        system = system.or_else(look::system);
        if let Some(look) = system.and_then(look::read)
            && watch.wants(&look, begin.elapsed(), saved_at)
            && let Err(error) = command::run("systemctl", &["start", "--no-block", READING])
        {
            eprintln!("The drives changed, and the reading did not start: {error}");
        }
        thread::sleep(PAUSE);
    }
}

fn saved_at() -> Option<SystemTime> {
    let file = Path::new(saved::DIRECTORY).join(saved::HEALTH);
    fs::metadata(file).ok()?.modified().ok()
}
