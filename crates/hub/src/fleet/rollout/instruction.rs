//! What the hub tells one machine in the answer to a push (K8 Section 8.2, ROL-009).

use super::{
    model::{Cause, Machine, Outcome, Reach, Release, Try},
    path::next_hop,
};
use crate::fleet::builds::Version;

/// The most tries of one version without the operator (ROL-032).
const MOST_TRIES: u8 = 2;

/// `press` is the version of an open "Try again" (ROL-032): the told version carries `again` only
/// when it is that version, also a release between (ROL-041) or the previous version.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Aim {
    /// The newest rollout whose step for the machine started (ROL-040).
    Forward {
        version: Version,
        press: Option<Version>,
    },
    /// "Roll back": the previous version of the machine (ROL-027, ROL-031).
    Back { press: Option<Version> },
}

/// The `update` member of an `Accepted`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Instruction {
    pub version: Version,
    pub again: bool,
}

fn ended(last: Option<Try>, version: Version, again: bool) -> bool {
    last.filter(|tried| tried.version == version)
        .is_some_and(|tried| match tried.outcome {
            // A rollback that the hub asked for spends no try of the version (ROL-032).
            Outcome::Installed | Outcome::RolledBack(Cause::Asked) => false,
            Outcome::Refused(_) => !again,
            Outcome::RolledBack(_) => !again && tried.tries >= MOST_TRIES,
        })
}

/// The hub repeats the same instruction with each push until this returns `None`.
#[must_use]
pub fn instruction(machine: &Machine, aim: Aim, held: &[Release]) -> Option<Instruction> {
    let said = machine.said.filter(|said| said.switch_on)?;
    if machine.held || machine.reach == Reach::TokenEnded {
        return None;
    }
    let installed = machine.installed?;
    match aim {
        Aim::Back { press } => {
            // A rollback goes only down (ROL-012), so a claimed higher `previous` gets nothing.
            let version = said.previous.filter(|previous| *previous < installed)?;
            Some(Instruction {
                version,
                again: press == Some(version),
            })
        }
        Aim::Forward { version, press } => {
            let hop = next_hop(installed, said.target?, version, held)?;
            let again = press == Some(hop);
            (!ended(said.last, hop, again)).then_some(Instruction {
                version: hop,
                again,
            })
        }
    }
}
