//! Two-drive protection (OS3-R42): turn it on, put a new drive in place of a missing one, and keep
//! both copies equal. Only root can use it; no page and no hub calls it yet.
pub(crate) mod compare;
pub(crate) mod cover;
mod decision;
mod entries;
pub(crate) mod filesystem;
mod job;
mod new_drive;
mod plan;
pub(crate) mod record;
mod refusal;
mod reports;
pub(crate) mod start;

use std::process::ExitCode;

use record::Kind;

/// Carry out one of the words of this part, or `None` when they are for another part.
#[must_use]
pub fn command(words: &[&str]) -> Option<ExitCode> {
    let result = match words {
        ["protect", "plan", "--drive", id] => plan::apply::show(Kind::Protect, id),
        ["protect", "apply"] => plan::apply::apply(Kind::Protect),
        ["replace", "plan", "--drive", id] => plan::apply::show(Kind::Replace, id),
        ["replace", "apply"] => plan::apply::apply(Kind::Replace),
        ["operation", "status"] => job::status::show().map_err(Into::into),
        ["operation", "resume"] => job::resume(),
        // For the units in `os/modules/drives.nix`.
        ["operation", "run"] => job::run(),
        ["operation", "started"] => compare::started().map_err(Into::into),
        ["operation", "stopping"] => compare::stopping().map_err(Into::into),
        _ => return None,
    };
    Some(match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => error.report(),
    })
}
