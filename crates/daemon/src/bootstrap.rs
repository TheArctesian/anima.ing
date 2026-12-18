//! `anima-daemon bootstrap`: gives a legacy daemon the second unit of ROL-015 (task U28; R-897,
//! ROL-044, ROL-018).
//!
//! A daemon from before the update function runs from a folder of the operator's choice (most
//! often `/usr/local/bin/anima-daemon`, written into `ExecStart=` by `anima-daemon install
//! --system`) and cannot update itself: the hub shows "Needs a manual installation". This command,
//! run once as root from the program of a signed release, finds that installation, checks the
//! release record and the program by itself (ROL-010), and installs the layout of the U3
//! system-unit record that the second unit needs: the program in `/usr/local/lib/anima-daemon`, the
//! daemon unit that starts it, and the two units of the update. The daemon's own folder
//! (`/var/lib/anima-daemon`: the enrolment, the device identity, the configuration, the token, the
//! buffer and the workspaces) is the same before and after, with the same owner and modes: the
//! bootstrap reads none of its files and changes none (ROL-018). It then checks the new daemon as
//! the second unit does (ROL-029, ROL-030) and puts the legacy installation back when the check
//! fails. Its journal makes a second run safe: a run that a stop cut short is rolled back first.
//!
//! Nothing here writes a token, the bytes of a record, a signature or a program to the output
//! (LOG-007): only paths, versions and fixed causes.

mod check;
mod command;
mod files;
mod journal;
pub mod layout;
mod legacy;
mod machine;
mod release;
mod rollback;
mod run;
mod setup;

#[cfg(test)]
mod tests;

pub use command::dispatch;
