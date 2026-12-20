//! Admit start-capable Docker commands where no installed `AnimaOS` dispatch exists: a Mac. Each
//! command runs directly, as on a Linux machine whose application root is not the one of `AnimaOS`.
use std::time::Instant;

use crate::{Command, Paths};

use super::{
    Fault,
    process::{self, Tail},
};

/// The command that a dispatch of `AnimaOS` would name; only Linux records it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Operation {
    Apply,
    Start,
    Restart,
}

pub(crate) const fn available(_paths: &Paths) -> bool {
    true
}

/// Run `command` after the last check `admitted` (K10 Section 6.4.6).
pub(super) fn run(
    paths: &Paths,
    _operation: Operation,
    command: &Command,
    (deadline, tail, admitted): (Instant, Option<&Tail>, &dyn Fn() -> Result<(), Fault>),
) -> Result<(), Fault> {
    admitted()?;
    match tail {
        Some(tail) => process::run_kept(paths, command, deadline, tail),
        None => process::run(paths, command, deadline),
    }
}
