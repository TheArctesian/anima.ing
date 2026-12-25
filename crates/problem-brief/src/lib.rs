//! The brief of a device: what the records of the hub say about its problems (PRB-009).
//!
//! Pure: [`brief`] takes the [`Facts`] and the time, and reads nothing. The `anima` command
//! collects the facts through the API; the hub makes the same brief for a run that a problem
//! starts. Each text of a device, an outside service or a person passes the redaction and becomes
//! one short line. [`for_agent`] puts all of them in a fence (PRB-010).

mod brief;
mod facts;
mod history;
mod repeats;
#[cfg(test)]
mod tests;
mod text;

pub use brief::{Brief, CheckProblem, Dependent, OtherProblem, Silence, brief};
pub use facts::{
    Beat, Change, Check, Device, Disk, Event, Facts, Peer, PeerCheck, Reading, Series, State,
};
pub use history::{History, Since, Trend};
pub use repeats::Repeated;
pub use text::{SUBJECT, for_agent, for_person};
