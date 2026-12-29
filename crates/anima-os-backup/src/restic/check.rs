//! Prove that the stored contents are whole.
use super::{
    HOUR, Repository, Request, UNEXPECTED, done,
    report::{self, CheckSummary},
};
use crate::failure::{Failure, Reason};

impl Repository<'_> {
    /// Checks the structure of the repository, and reads back one part of `parts` of its contents.
    ///
    /// # Errors
    /// The place is away or in use, or the check found damage.
    pub fn check(&self, (part, parts): (u32, u32)) -> Result<(), Failure> {
        if part == 0 || part > parts {
            return Err(Failure::refused("The part to check is not valid."));
        }
        self.ready()?;
        self.alone(|| self.check_once((part, parts)))
    }

    /// Does work that a lock at the place can refuse. Work that lost its power leaves a lock.
    /// `unlock` removes a lock only when its program was on this server and is gone, or when nobody
    /// renewed it for 30 minutes. The lock of a live program, here or elsewhere, stays.
    pub(super) fn alone<T>(
        &self,
        mut work: impl FnMut() -> Result<T, Failure>,
    ) -> Result<T, Failure> {
        match work() {
            Err(failure) if failure.reason == Reason::Busy => {
                let ended = self.run(Request::short(vec!["unlock".into()]), &mut |_| ())?;
                done(&ended, Reason::TargetAway)?;
                work()
            }
            result => result,
        }
    }

    fn check_once(&self, (part, parts): (u32, u32)) -> Result<(), Failure> {
        let request = Request {
            limit: 24 * HOUR,
            ..Request::short(vec![
                "check".into(),
                format!("--read-data-subset={part}/{parts}").into(),
            ])
        };
        let mut summary = None;
        let ended = self.run(request, &mut |line| {
            summary = report::message::<CheckSummary>(line, "summary").or(summary.take());
        })?;
        // restic also counts "in use" as an error of the check, so the status decides first.
        let found = summary.as_ref().map_or(0, |summary| summary.num_errors);
        if ended.stopped.is_none() && ended.status == Some(1) && found > 0 {
            return Err(Reason::CheckFailed.into());
        }
        done(&ended, Reason::Incomplete)?;
        summary.map(drop).ok_or(UNEXPECTED)
    }
}
