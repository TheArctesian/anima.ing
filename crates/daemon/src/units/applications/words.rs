//! What "Manage applications" says of its result: a line for the terminal, one fixed word for the
//! desktop application.

use super::dialog::DialogError;
use super::offer::Error;
use crate::units::launcher::offer::Offer;

/// The word of the desktop application for each result of [`on`] or [`off`].
#[must_use]
pub fn answer(turned_on: bool, offer: &Offer) -> &'static str {
    match (turned_on, offer) {
        (true, Offer::Done) => "on",
        (false, Offer::Done) => "off",
        (true, Offer::NotNeeded) => "already-on",
        (false, Offer::NotNeeded) => "already-off",
        (_, Offer::Declined) => "declined",
        (_, Offer::NoTerminal) => "failed",
    }
}

/// The word of the desktop application for each [`Error`].
#[must_use]
pub fn error_word(error: &Error) -> &'static str {
    match error {
        Error::NoSystemEngine => "no-engine",
        Error::NoDockerPrograms => "no-docker",
        Error::NotBeside(_) => "not-beside",
        Error::Root => "root",
        Error::DockerRight => "docker-right",
        Error::Dialog(DialogError::NoPkexec) => "no-dialog",
        Error::Dialog(DialogError::TimedOut) => "timed-out",
        Error::NotRoot
        | Error::Program(_)
        | Error::Temporary(_)
        | Error::Run(_)
        | Error::Failed
        | Error::Dialog(_) => "failed",
    }
}

/// The line on standard error for each result of [`on`] or [`off`].
#[must_use]
pub fn said(turned_on: bool, offer: &Offer) -> &'static str {
    match (turned_on, offer) {
        (true, Offer::NotNeeded) => "Manage applications is already on.",
        (true, Offer::Done) => {
            "Manage applications is on. The hub can now queue container work for this machine."
        }
        (false, Offer::NotNeeded) => "Manage applications is already off.",
        (false, Offer::Done) => {
            "Manage applications is off. The applications that Anima installed keep running."
        }
        (_, Offer::Declined) => "Nothing changed.",
        (_, Offer::NoTerminal) => {
            "Nothing changed: run this command in a terminal, where sudo can ask for the password."
        }
    }
}
