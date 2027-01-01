//! How well the files are protected now, in one word. Nothing but a whole and compared mirror, that
//! a job has finished, is `protected`.
use serde::{Deserialize, Serialize};

use super::{
    compare::{self, Copies},
    record::{self, Kind},
    start::{self, Start},
};

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Cover {
    None,
    Converting,
    /// Each file has two copies that were compared. A file without checksums has two copies too,
    /// but nothing can tell which one is right when they differ. That is so for the journal of the
    /// system: systemd turns checksums off for it (`journal-nocow.conf`).
    Protected,
    Degraded,
    Repairing,
    /// The start stopped, and a person must choose a drive.
    Choose,
    Unknown,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Work {
    None,
    Open(Kind),
    Failed(Kind),
}

/// What is not in the reports of the filesystem.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Standing {
    pub start: Start,
    pub work: Work,
    pub copies: Copies,
}

/// What the filesystem reports.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Mirror {
    pub members: usize,
    pub incomplete: bool,
    pub mirrored: bool,
}

pub fn standing() -> Standing {
    let work = match record::operation() {
        Ok(Some(operation)) if operation.active() => Work::Open(operation.kind),
        Ok(Some(operation)) if operation.failed() => Work::Failed(operation.kind),
        Ok(_) => Work::None,
        // A record that cannot be read can hide a job that did not end.
        Err(_) => Work::Failed(Kind::Check),
    };
    Standing {
        start: start::read(),
        work,
        copies: compare::copies(),
    }
}

pub fn cover(standing: &Standing, mirror: Mirror) -> Cover {
    let alone = matches!(standing.start, Start::Alone(_));
    match standing.work {
        _ if standing.start == Start::Stopped => Cover::Choose,
        Work::Open(Kind::Replace) => Cover::Repairing,
        _ if mirror.incomplete || alone => Cover::Degraded,
        Work::Open(Kind::Protect) => Cover::Converting,
        _ if mirror.members < 2 => Cover::None,
        Work::Open(Kind::Check) => Cover::Repairing,
        Work::Failed(Kind::Protect) => Cover::Converting,
        Work::Failed(_) => Cover::Degraded,
        Work::None if mirror.members > 2 || !mirror.mirrored => Cover::Converting,
        Work::None if standing.start != Start::Both => Cover::Unknown,
        Work::None => match standing.copies {
            Copies::Equal => Cover::Protected,
            Copies::NotCompared => Cover::Repairing,
            Copies::Differ => Cover::Degraded,
            Copies::Unknown => Cover::Unknown,
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const WHOLE: Mirror = Mirror {
        members: 2,
        incomplete: false,
        mirrored: true,
    };

    fn standing(start: Start, work: Work) -> Standing {
        Standing {
            start,
            work,
            copies: Copies::Equal,
        }
    }

    #[test]
    fn only_a_whole_compared_mirror_with_no_open_job_is_protected() {
        let good = standing(Start::Both, Work::None);
        assert_eq!(cover(&good, WHOLE), Cover::Protected);
        let single = Mirror {
            mirrored: false,
            ..WHOLE
        };
        assert_eq!(cover(&good, single), Cover::Converting);
        let gone = Mirror {
            incomplete: true,
            ..WHOLE
        };
        assert_eq!(cover(&good, gone), Cover::Degraded);
        for (copies, state) in [
            (Copies::NotCompared, Cover::Repairing),
            (Copies::Differ, Cover::Degraded),
            (Copies::Unknown, Cover::Unknown),
        ] {
            let other = Standing {
                copies,
                ..good.clone()
            };
            assert_eq!(cover(&other, WHOLE), state);
        }
        for start in [Start::Unknown, Start::Single, Start::Joining] {
            assert_eq!(cover(&standing(start, Work::None), WHOLE), Cover::Unknown);
        }
    }

    #[test]
    fn an_old_copy_that_is_connected_does_not_count_as_a_second_drive() {
        let alone = standing(Start::Alone("A".into()), Work::None);
        assert_eq!(cover(&alone, WHOLE), Cover::Degraded);
    }

    #[test]
    fn a_job_is_never_protected_before_its_last_step() {
        for kind in [Kind::Protect, Kind::Replace, Kind::Check] {
            for work in [Work::Open(kind), Work::Failed(kind)] {
                for start in [Start::Both, Start::Joining, Start::Single] {
                    assert_ne!(cover(&standing(start, work), WHOLE), Cover::Protected);
                }
            }
        }
        let turning_on = standing(Start::Single, Work::Open(Kind::Protect));
        let one = Mirror {
            members: 1,
            incomplete: false,
            mirrored: false,
        };
        assert_eq!(cover(&turning_on, one), Cover::Converting);
        let repair = standing(Start::Alone("A".into()), Work::Open(Kind::Replace));
        assert_eq!(cover(&repair, WHOLE), Cover::Repairing);
    }

    #[test]
    fn one_drive_has_no_protection_and_a_stopped_start_needs_a_person() {
        let one = Mirror {
            members: 1,
            incomplete: false,
            mirrored: false,
        };
        for start in [Start::Single, Start::Unknown] {
            assert_eq!(cover(&standing(start, Work::None), one), Cover::None);
        }
        let stopped = standing(Start::Stopped, Work::None);
        assert_eq!(cover(&stopped, WHOLE), Cover::Choose);
    }
}
