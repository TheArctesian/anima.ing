//! Marks on stored copies, and the delete of old copies and of what only they used.
use std::{cell::RefCell, ffi::OsString};

use serde::Deserialize;

use super::{HOUR, Repository, Request, UNEXPECTED, done, report};
use crate::{
    failure::{Failure, Reason},
    thing::CopyId,
};

/// What a copy is marked with, as tags of restic beside the name of the thing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mark {
    /// Everything was read. A copy without this mark is not known to be complete.
    Complete,
    /// A person started it.
    Asked,
    /// The cleanup never deletes it.
    Keep,
}

impl Mark {
    #[must_use]
    pub const fn tag(self) -> &'static str {
        match self {
            Self::Complete => "complete",
            Self::Asked => "asked",
            Self::Keep => "keep",
        }
    }
}

#[derive(Deserialize)]
struct Changed {
    new_snapshot_id: CopyId,
}

impl Repository<'_> {
    /// Marks a copy. restic stores it again under a new identifier, which this returns.
    ///
    /// # Errors
    /// The place is away or read-only, or it does not hold the copy.
    pub fn mark(&self, copy: &CopyId, marks: &[Mark]) -> Result<CopyId, Failure> {
        self.writable()?;
        self.ready()?;
        let tags: Vec<_> = marks.iter().map(|mark| mark.tag()).collect();
        let made = RefCell::new(None);
        self.alone(|| {
            let copy = copy.to_string();
            let arguments = ["tag", "--add", &tags.join(","), "--", &copy].map(OsString::from);
            let ended = self.run(Request::short(arguments.into()), &mut |line| {
                if let Some(changed) = report::message::<Changed>(line, "changed") {
                    made.replace(Some(changed));
                }
            })?;
            done(&ended, Reason::TargetAway)
        })?;
        made.into_inner()
            .map(|changed| changed.new_snapshot_id)
            .ok_or(UNEXPECTED)
    }

    /// Takes exactly these copies off the list. Their contents stay until [`Self::prune`].
    ///
    /// # Errors
    /// The place is away, read-only or in use.
    pub fn forget(&self, copies: &[CopyId]) -> Result<(), Failure> {
        self.writable()?;
        self.ready()?;
        if copies.is_empty() {
            return Err(Failure::refused("Name the copies to delete."));
        }
        self.alone(|| {
            let mut arguments: Vec<OsString> = vec!["forget".into(), "--".into()];
            arguments.extend(copies.iter().map(|copy| copy.to_string().into()));
            let ended = self.run(Request::short(arguments), &mut |_| ())?;
            done(&ended, Reason::TargetAway)
        })
    }

    /// Deletes the contents that no copy uses.
    ///
    /// # Errors
    /// The place is away, read-only or in use.
    pub fn prune(&self) -> Result<(), Failure> {
        self.writable()?;
        self.ready()?;
        self.alone(|| {
            let request = Request {
                limit: 4 * HOUR,
                ..Request::short(vec!["prune".into()])
            };
            done(&self.run(request, &mut |_| ())?, Reason::Incomplete)
        })
    }
}
