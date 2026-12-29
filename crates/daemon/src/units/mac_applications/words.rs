//! What "Manage applications" says of its result: a line for the terminal, one fixed word for the
//! desktop application.

use super::offer::Error;
use crate::units::native_jobs::offer::Done;

/// The word of the desktop application for each result of [`on`] or [`off`].
pub const fn answer(turned_on: bool, done: &Done) -> &'static str {
    match (turned_on, done) {
        (true, Done::Changed) => "on",
        (false, Done::Changed) => "off",
        (true, Done::NotNeeded) => "already-on",
        (false, Done::NotNeeded) => "already-off",
        (_, Done::Declined) => "declined",
        (_, Done::NoTerminal) => "failed",
    }
}

/// The word of the desktop application for each [`Error`].
pub const fn error_word(error: &Error) -> &'static str {
    match error {
        Error::NoEngine | Error::NoSession => "no-engine",
        Error::NoDockerPrograms => "no-docker",
        Error::NotBeside(_) => "not-beside",
        Error::Root => "root",
        Error::TimedOut => "timed-out",
        Error::ServerOnly
        | Error::SocketPath
        | Error::User
        | Error::Signature
        | Error::Folder(_)
        | Error::Temporary(_)
        | Error::Run(_)
        | Error::Failed => "failed",
    }
}

/// The line on standard error for each result of [`on`] or [`off`].
pub const fn said(turned_on: bool, done: &Done) -> &'static str {
    match (turned_on, done) {
        (true, Done::NotNeeded) => "Manage applications is already on.",
        (true, Done::Changed) => {
            "Manage applications is on. The applications program runs as this user with the Docker engine of this user."
        }
        (false, Done::NotNeeded) => "Manage applications is already off.",
        (false, Done::Changed) => {
            "Manage applications is off. The applications that Anima installed keep running."
        }
        (_, Done::Declined) => "Nothing changed.",
        (_, Done::NoTerminal) => {
            "Nothing changed: run this command in a terminal, where sudo can ask for the password."
        }
    }
}
