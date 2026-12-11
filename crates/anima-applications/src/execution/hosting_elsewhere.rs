//! Admit start-capable Docker commands where no installed `AnimaOS` dispatch exists: a Mac. Each
//! command runs directly, as on a Linux machine whose application root is not the one of `AnimaOS`.
use std::time::Instant;

use crate::{Command, Paths};

use super::{Fault, process};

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

pub(super) fn run(
    paths: &Paths,
    _operation: Operation,
    command: &Command,
    deadline: Instant,
) -> Result<(), Fault> {
    process::run(paths, command, deadline)
}
