//! The first sign-in of an entry (HOST-072, task H324): an entry that a person wrote says how a
//! person first signs in, with a short note in plain text that the entry page shows.

use crate::{
    Code,
    entry::{Anima, SignIn},
    fields::is_plain,
};

/// The most characters of the note.
const LONGEST: usize = 120;

/// The sign-in is given when a person wrote the entry, its note is plain, a value that Hosting
/// shows is in `shown_once`, and a log is of a service of the file. `services` is `None` for a
/// file that the rules refused, whose services are not known.
pub(crate) fn check(anima: &Anima, services: Option<&[String]>) -> Option<Code> {
    let sound = match &anima.sign_in {
        None => anima.origin.is_some(),
        Some(sign_in) => {
            let kind = match sign_in {
                SignIn::ShownOnce { variable, .. } => anima.shown_once.contains_key(variable),
                SignIn::ContainerLog { service, .. } => {
                    services.is_none_or(|services| services.contains(service))
                }
                SignIn::FixedPassword { .. } | SignIn::FirstVisit { .. } | SignIn::None { .. } => {
                    true
                }
            };
            kind && is_plain(sign_in.note(), LONGEST)
        }
    };
    (!sound).then_some(Code::SignInNotDescribed)
}
