//! The one drive job and the two members, in `/persist/anima-drives`.
use std::path::Path;

use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::new_drive::{Layout, Target};
use crate::{Result, clock, saved};

const OPERATION: &str = "operation.json";
const MIRROR: &str = "mirror.json";

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Kind {
    Protect,
    Replace,
    /// Compare both copies after a stop that was not clean.
    Check,
}

/// In the order of the work.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Phase {
    Marking,
    Erasing,
    Joining,
    Balancing,
    Checking,
    CopyingBoot,
    Finishing,
    Done,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq, Serialize)]
pub struct Failure {
    pub code: String,
    pub message: String,
}

/// The drive that is erased, and what it becomes.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct Change {
    pub target: Target,
    pub layout: Layout,
    /// The label of its boot partition, which the other drive does not have.
    pub boot_label: String,
    /// The number of the missing member that it replaces.
    pub replaces: Option<u64>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Operation {
    schema: u8,
    pub id: Uuid,
    pub kind: Kind,
    pub phase: Phase,
    pub started_at: String,
    pub ended_at: Option<String>,
    pub error: Option<Failure>,
    /// Differences between the copies that were corrected.
    pub corrected: u64,
    pub filesystem: Uuid,
    pub change: Option<Change>,
}

impl Operation {
    pub fn new(kind: Kind, filesystem: Uuid, change: Option<Change>) -> Self {
        Self {
            schema: 1,
            id: Uuid::now_v7(),
            kind,
            phase: if kind == Kind::Check {
                Phase::Checking
            } else {
                Phase::Marking
            },
            started_at: clock::now(),
            ended_at: None,
            error: None,
            corrected: 0,
            filesystem,
            change,
        }
    }

    pub fn active(&self) -> bool {
        self.ended_at.is_none()
    }

    pub fn failed(&self) -> bool {
        self.error.is_some()
    }

    pub fn reach(&mut self, phase: Phase) -> Result<()> {
        self.phase = phase;
        self.save()
    }

    pub fn end(&mut self, error: Option<Failure>) -> Result<()> {
        if error.is_none() {
            self.phase = Phase::Done;
        }
        self.error = error;
        self.ended_at = Some(clock::now());
        self.save()
    }

    /// Go on with a job that failed. Its phase is where it goes on.
    pub fn resume(&mut self) -> Result<()> {
        self.error = None;
        self.ended_at = None;
        self.save()
    }

    fn or_its_end(self, kept: Option<Self>) -> Self {
        kept.filter(|kept| self.active() && kept.id == self.id)
            .unwrap_or(self)
    }

    pub fn save(&self) -> Result<()> {
        saved::write(OPERATION, self)
    }
}

pub fn operation() -> Result<Option<Operation>> {
    saved::read(OPERATION)
}

/// The end of a job that could not be written to the system drive.
const KEPT: &str = "drive-operation.json";

pub fn keep_for_this_start(operation: &Operation) -> Result<()> {
    saved::keep_for_this_start(KEPT, operation)
}

/// The job with its end, also when only this start knows it.
pub fn operation_with_its_end() -> Result<Option<Operation>> {
    let kept = saved::kept_for_this_start(KEPT).ok().flatten();
    Ok(operation()?.map(|operation| operation.or_its_end(kept)))
}

/// A member of the mirrored system, so that a missing one can still be named.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq, Serialize)]
pub struct Recorded {
    pub devid: u64,
    pub model: Option<String>,
    pub serial: Option<String>,
    pub bytes: u64,
}

pub fn mirror() -> Result<Option<Vec<Recorded>>> {
    saved::read(MIRROR)
}

pub fn save_mirror(members: &[Recorded]) -> Result<()> {
    saved::write(MIRROR, &members)
}

pub fn folder() -> &'static Path {
    Path::new(saved::DIRECTORY)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_end_that_only_this_start_knows_is_shown_for_its_own_open_job() {
        let open = Operation::new(Kind::Replace, Uuid::nil(), None);
        let mut ended = open.clone();
        ended.ended_at = Some(clock::now());
        ended.error = Some(Failure {
            code: "server-read-only".into(),
            message: "why".into(),
        });
        assert_eq!(open.clone().or_its_end(Some(ended.clone())), ended);
        assert_eq!(open.clone().or_its_end(None), open);
        let later = Operation::new(Kind::Replace, Uuid::nil(), None);
        assert_eq!(later.clone().or_its_end(Some(ended.clone())), later);
        let mut written = ended.clone();
        written.error = None;
        assert_eq!(written.clone().or_its_end(Some(ended)), written);
    }
}
