//! The actions of bots that only the person in the Anima app or a browser may do: "Who may ask" and
//! the copies of sign-ins on the hub (R-NEW-codev6i, THR-262, THR-264, THR-268). The hub refuses
//! the token of the command line for them, as it refuses an API key and an AI agent, so these
//! commands send nothing and say where to do it.

use crate::failure::{Failure, Hint};

/// The refusal of `action`, which only the person in the app or a browser may do.
#[must_use]
pub fn refused(action: &str) -> Failure {
    Failure::Forbidden {
        message: format!(
            "Only the person in the Anima app or a browser can {action}: the hub refuses the \
             token of the command line for it."
        ),
        hint: Some(Hint::say("Open the bot in Code, in the Anima app.")),
    }
}
