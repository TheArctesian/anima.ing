//! Admit start-capable Docker commands on the installed system.
use std::time::Instant;

use anima_os_maintenance::{
    cutover::APPLICATION_ROOT,
    hosting::{self, Dispatch, Operation},
};

use crate::{Command, Paths};

use super::{
    Fault,
    process::{self, Tail},
};

pub(crate) fn available(paths: &Paths) -> bool {
    paths.root != APPLICATION_ROOT || hosting::available().is_ok()
}

/// Run `command` after the admission of the dispatch and then the last check `admitted`: on
/// Anima OS a busy machine fails before the program sends `starting` (K10 Section 6.4.6).
pub(super) fn run(
    paths: &Paths,
    operation: Operation,
    command: &Command,
    (deadline, tail, admitted): (Instant, Option<&Tail>, &dyn Fn() -> Result<(), Fault>),
) -> Result<(), Fault> {
    let run = || match tail {
        Some(tail) => process::run_kept(paths, command, deadline, tail),
        None => process::run(paths, command, deadline),
    };
    if paths.root != APPLICATION_ROOT {
        admitted()?;
        return run();
    }
    let dispatch = Dispatch::begin(operation).map_err(|error| {
        eprintln!("hosting dispatch: {error}");
        Fault::HostingBusy
    })?;
    if let Err(fault) = admitted() {
        // Nothing ran: the dispatch ends with no command.
        dispatch.finished().map_err(|error| {
            eprintln!("hosting dispatch: {error}");
            Fault::HostingUnconfirmed
        })?;
        return Err(fault);
    }
    let result = run();
    if !matches!(result, Ok(()) | Err(Fault::UnsafePlan | Fault::Spawn(_))) {
        return Err(Fault::HostingUnconfirmed);
    }
    dispatch.finished().map_err(|error| {
        eprintln!("hosting dispatch: {error}");
        Fault::HostingUnconfirmed
    })?;
    result
}
