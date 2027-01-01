//! The messages of a sign-in of the hub itself (K12 Section 8.4): the vendor's own program signs in
//! on the runner, a person approves at the vendor, and the hub keeps the login file. The codes and
//! the login file have no `Debug` and are wiped on drop (LOG-007).

use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::values::Program;
use crate::secret::{LoginCode, SignIn, login_code_text, sign_in_base64};

/// The longest address of a vendor page.
const LONGEST_ADDRESS: usize = 2048;

/// Starts the sign-in of a program.
#[derive(Debug, Serialize, Deserialize)]
pub struct Login {
    pub login: Uuid,
    pub program: Program,
    /// The account that the hub will write (THR-348).
    pub account: Uuid,
}

/// The code that the page of the vendor showed to the person.
#[derive(Serialize, Deserialize)]
pub struct LoginReply {
    pub login: Uuid,
    #[serde(with = "login_code_text")]
    pub code: LoginCode,
}

/// Ends a sign-in.
#[derive(Debug, Serialize, Deserialize)]
pub struct LoginCancel {
    pub login: Uuid,
}

/// Where a sign-in is. A sign-in that worked has no step: it ends with [`LoginDone`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LoginState {
    /// The runner installs the program first (K12 Section 6).
    Installing,
    /// The person has to approve at the vendor.
    Challenge,
    /// The program checks the code of the person.
    Checking,
    Failed,
    Expired,
    Cancelled,
}

/// What the person has to do at the vendor.
#[derive(Serialize, Deserialize)]
pub struct Challenge {
    /// The page of the vendor.
    pub url: String,
    /// The one-time code to enter there, for a program that shows one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub code: Option<ShownCode>,
}

/// A one-time code that the program shows.
#[derive(Serialize, Deserialize)]
#[serde(transparent)]
pub struct ShownCode(#[serde(with = "login_code_text")] pub LoginCode);

/// A step of a sign-in.
#[derive(Serialize, Deserialize)]
pub struct LoginStep {
    pub login: Uuid,
    pub state: LoginState,
    /// With [`LoginState::Challenge`], and only then.
    #[serde(flatten)]
    pub challenge: Option<Challenge>,
}

/// The sign-in worked: the login file of the program.
#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LoginDone {
    pub login: Uuid,
    #[serde(with = "sign_in_base64")]
    pub sign_in: SignIn,
}

/// A challenge names an `https` page, and no other state names one.
pub(super) fn step_holds(step: &LoginStep) -> bool {
    match (&step.challenge, step.state) {
        (Some(challenge), LoginState::Challenge) => {
            challenge.url.len() <= LONGEST_ADDRESS
                && challenge.url.starts_with("https://")
                && challenge.url.bytes().all(|b| b.is_ascii_graphic())
        }
        (None, state) => state != LoginState::Challenge,
        (Some(_), _) => false,
    }
}

#[cfg(test)]
#[path = "login_tests.rs"]
mod tests;
