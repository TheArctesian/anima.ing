//! The devices that use this computer as a VPN exit now, as its device link counts them (UPD-013,
//! R-899). No rule of the link is here: `exit.Peers` of `anima-link` counts them. Nothing here is
//! logged: the refusal of the link names its folder (LOG-007).

use std::{ffi::OsString, path::Path};

use crate::carried::run::{Invocation, ProgramError, run};

use super::{CTL_LIMIT, PROGRAM, environment, folders, printed};

/// What the device link of this computer says about the devices that use this computer as a VPN exit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExitPeers {
    /// No device link runs on the folder of this computer, so no device goes out through it.
    NoLink,
    /// The link counts this many devices now.
    Counted(u32),
    /// A link may run, and what it said was not read.
    Unknown,
}

impl ExitPeers {
    /// Whether a restart may cut a device that uses this computer as an exit (UPD-003, UPD-013).
    #[must_use]
    pub fn may_be_used(self) -> bool {
        // A link that runs and does not say may still carry other devices, and a restart would cut
        // them: only a count of none, or no link at all, lets the app restart by itself.
        !matches!(self, Self::NoLink | Self::Counted(0))
    }

    /// What one `ctl status` of the link gave.
    pub(super) fn of(answer: &Result<Vec<u8>, ProgramError>) -> Self {
        match answer {
            Ok(status) => printed::exit_peers(status).map_or(Self::Unknown, Self::Counted),
            Err(ProgramError::Failed(said)) if said.starts_with(printed::NO_LINK) => Self::NoLink,
            Err(_) => Self::Unknown,
        }
    }
}

/// Asks the device link of this computer, whether the app or a unit of the user runs it: a restart
/// into an update stops the link of the app, and the next start puts the new program in the unit.
/// Blocks for at most [`CTL_LIMIT`].
pub fn exit_peers() -> ExitPeers {
    let Ok(folders) = folders() else {
        return ExitPeers::Unknown;
    };
    let program = crate::carried::program(PROGRAM);
    asked(
        program.as_deref(),
        &folders.device,
        &environment(|name| std::env::var_os(name)),
    )
}

/// `program` is the `anima-link` that the app carries; none when it carries no link program.
pub(super) fn asked(
    program: Option<&Path>,
    folder: &Path,
    env: &[(&'static str, OsString)],
) -> ExitPeers {
    // `anima-link device` runs only on its folder: a computer that has not joined runs no link.
    if !folder.is_dir() {
        return ExitPeers::NoLink;
    }
    let Some(program) = program else {
        return ExitPeers::Unknown;
    };
    let args = [
        OsString::from("ctl"),
        OsString::from("-state"),
        folder.as_os_str().to_owned(),
        OsString::from("status"),
    ];
    let invocation = Invocation {
        program,
        args: &args.each_ref(),
        env,
        limit: CTL_LIMIT,
    };
    ExitPeers::of(&run(&invocation))
}
