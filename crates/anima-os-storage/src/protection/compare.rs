//! When both copies must be compared again.
//!
//! A drive that was lost just before the last write looks like a power cut, so the start uses both
//! drives. A file says that the last stop was clean with both drives equal. It is there only
//! between a clean stop and the next start; without it, the copies are compared.
use std::{fs, io, path::Path, time::Duration};

use anima_os_disks::disks;
use anima_os_maintenance::durable;
use serde::{Deserialize, Serialize};

use super::{
    filesystem::Filesystem,
    record::{self, Kind, Operation, Phase},
    start::{self, Start},
};
use crate::{PERSIST, Result, btrfs, records, saved};

/// On the mirrored filesystem: the last stop was clean.
const EQUAL: &str = "in-step.json";
/// Of this start: whether the copies were equal at its beginning or were compared since.
const THIS_START: &str = "/run/anima-os/drives-compared.json";
/// Whether the two copies are equal now, as far as this program can know.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Copies {
    Equal,
    /// Not since a stop that was not clean.
    NotCompared,
    /// A read or a write on one drive failed after the last comparison.
    Differ,
    /// The error counters cannot be read.
    Unknown,
}

const LIMIT: Duration = Duration::from_secs(30);

#[derive(Deserialize, Serialize)]
struct Compared {
    equal: bool,
    /// The error counters at that moment. A write that failed later makes the copies differ.
    errors: u64,
}

#[derive(Deserialize, Serialize)]
struct CleanStop {
    schema: u8,
    errors: u64,
}

/// At the start of the system: take the file, so that a power cut from now on is seen.
pub fn started() -> Result<()> {
    crate::require_root("Comparing the drives needs local root authority.")?;
    if this_start()?.is_some() {
        return Ok(());
    }
    let clean: Option<CleanStop> = saved::read(EQUAL)?;
    if clean.is_some() {
        fs::remove_file(record::folder().join(EQUAL))?;
        rustix::fs::syncfs(fs::File::open(PERSIST)?).map_err(io::Error::from)?;
    }
    let errors = errors()?;
    remember(&Compared {
        equal: clean.is_some_and(|clean| clean.errors == errors),
        errors,
    })
}

/// At a clean stop: leave the file when both drives work, no job is open and no write failed.
pub fn stopping() -> Result<()> {
    crate::require_root("Comparing the drives needs local root authority.")?;
    let Some(compared) = this_start()? else {
        return Ok(());
    };
    let open =
        record::operation()?.is_some_and(|operation| operation.active() || operation.failed());
    let filesystem = Filesystem::read(&disks::scan()?)?;
    let both = filesystem.working().count() == 2 && filesystem.missing().count() == 0;
    if compared.equal && !open && both && errors()? == compared.errors {
        let clean = CleanStop {
            schema: 1,
            errors: compared.errors,
        };
        saved::write(EQUAL, &clean)?;
    }
    Ok(())
}

/// After a comparison. `before` are the error counters from before it: when they rose since, a
/// drive failed in the meantime or the comparison corrected something, and the answer is false.
pub fn now_equal(before: u64) -> Result<bool> {
    let equal = errors()? == before;
    remember(&Compared {
        equal,
        errors: before,
    })?;
    Ok(equal)
}

pub fn copies() -> Copies {
    match this_start() {
        Ok(Some(compared)) if compared.equal => {
            errors().map_or(Copies::Unknown, |errors| compared.after(errors))
        }
        Ok(_) => Copies::NotCompared,
        Err(_) => Copies::Unknown,
    }
}

impl Compared {
    fn after(&self, errors: u64) -> Copies {
        if self.errors == errors {
            Copies::Equal
        } else {
            Copies::Differ
        }
    }
}

/// Put the comparison in the record when it is due. The job at work compares by itself, and it
/// does so again when the system started in the middle of it.
pub fn ask_for_check() -> Result<()> {
    let equal = copies() == Copies::Equal;
    let operation = record::operation()?;
    match due(&start::read(), equal, operation.as_ref()) {
        Due::No => Ok(()),
        Due::Again => match operation {
            Some(mut operation) => {
                operation.phase = operation.phase.min(Phase::Checking);
                operation.resume()
            }
            None => Ok(()),
        },
        Due::New => {
            let filesystem = Filesystem::read(&disks::scan()?)?;
            Operation::new(Kind::Check, filesystem.uuid, None).save()
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
enum Due {
    No,
    /// The open job goes on, and not from later than its comparison.
    Again,
    New,
}

fn due(start: &Start, equal: bool, operation: Option<&Operation>) -> Due {
    if !matches!(start, Start::Both | Start::Joining) {
        return Due::No;
    }
    let open = operation.filter(|operation| operation.active() || operation.failed());
    match open {
        // No stop counts as clean while a job is open, so `equal` here is from a comparison since
        // the start.
        Some(operation) if operation.kind != Kind::Check => {
            // A start in the middle of a job uses both drives also when one of them was away, so a
            // job that had failed must not wait for a person.
            let waits =
                operation.failed() && operation.phase > Phase::Joining && *start == Start::Joining;
            if !equal && (waits || operation.phase > Phase::Checking) {
                Due::Again
            } else {
                Due::No
            }
        }
        Some(operation) if operation.active() => Due::No,
        _ if equal => Due::No,
        _ => Due::New,
    }
}

/// All error counters of the members. The filesystem keeps them over a restart.
pub fn errors() -> Result<u64> {
    let members = btrfs::members(PERSIST, LIMIT)?;
    Ok(members
        .values()
        .map(|errors| errors.read + errors.write + errors.corruption)
        .sum())
}

fn this_start() -> Result<Option<Compared>> {
    let bytes = records::protected(Path::new(THIS_START), 4096)?;
    Ok(bytes.and_then(|bytes| serde_json::from_slice(&bytes).ok()))
}

fn remember(compared: &Compared) -> Result<()> {
    let bytes = serde_json::to_vec(compared)?;
    Ok(durable::replace(Path::new(THIS_START), &bytes, 0o600)?)
}

#[cfg(test)]
mod tests {
    use super::*;
    use uuid::Uuid;

    fn operation(kind: Kind, phase: Phase, failed: bool) -> Operation {
        let mut operation = Operation::new(kind, Uuid::nil(), None);
        operation.phase = phase;
        if failed {
            operation.ended_at = Some("then".into());
            operation.error = Some(record::Failure {
                code: "x".into(),
                message: "x".into(),
            });
        }
        operation
    }

    #[test]
    fn a_stop_that_was_not_clean_asks_for_one_comparison() {
        assert_eq!(due(&Start::Both, false, None), Due::New);
        assert_eq!(due(&Start::Both, true, None), Due::No);
        for start in [Start::Single, Start::Alone("A".into()), Start::Unknown] {
            assert_eq!(due(&start, false, None), Due::No);
        }
        let open = operation(Kind::Check, Phase::Checking, false);
        assert_eq!(due(&Start::Both, false, Some(&open)), Due::No);
        let failed = operation(Kind::Check, Phase::Checking, true);
        assert_eq!(due(&Start::Both, false, Some(&failed)), Due::New);
        assert_eq!(due(&Start::Both, true, Some(&failed)), Due::No);
    }

    #[test]
    fn a_start_in_the_middle_of_a_job_compares_again_before_the_marks_go() {
        for phase in [Phase::CopyingBoot, Phase::Finishing] {
            for failed in [false, true] {
                let job = operation(Kind::Replace, phase, failed);
                assert_eq!(due(&Start::Joining, false, Some(&job)), Due::Again);
                assert_eq!(due(&Start::Both, false, Some(&job)), Due::Again);
                assert_eq!(due(&Start::Joining, true, Some(&job)), Due::No);
            }
        }
        let failed = operation(Kind::Protect, Phase::Balancing, true);
        assert_eq!(due(&Start::Joining, false, Some(&failed)), Due::Again);
        let lost = operation(Kind::Replace, Phase::Joining, true);
        assert_eq!(due(&Start::Joining, false, Some(&lost)), Due::No);
        let early = operation(Kind::Protect, Phase::Balancing, false);
        assert_eq!(due(&Start::Joining, false, Some(&early)), Due::No);
    }

    #[test]
    fn a_failed_write_after_the_comparison_makes_the_copies_differ() {
        let compared = Compared {
            equal: true,
            errors: 4,
        };
        assert_eq!(compared.after(4), Copies::Equal);
        assert_eq!(compared.after(5), Copies::Differ);
        // The counters were reset, so nobody knows what they hid.
        assert_eq!(compared.after(0), Copies::Differ);
    }
}
