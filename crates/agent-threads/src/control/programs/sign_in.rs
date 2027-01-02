//! The sign-in of a person to an agent program of this computer, which the app starts (THR-358).
//! The program of the vendor makes it and keeps it. The runner gives a client the page to open, the
//! one-time code for that page when it needs one, and how the sign-in stands: never a token, and
//! never the text of the program. An API key goes only the other way, one time.

use serde::{Deserialize, Serialize};
use zeroize::Zeroizing;

use crate::drive::Program;

mod pages;
pub use pages::{code_ok, copilot_page, device_page, page_ok};

/// The most seconds of one sign-in, as the vendors give their codes.
pub const LONGEST_SIGN_IN: u64 = 600;

/// What the person signs a program in with.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SignInWith {
    /// The Copilot plan of a GitHub account.
    GithubCopilot,
    OpencodeAccount,
    /// An API key that the person types, for a provider that has no sign-in in a browser.
    AnthropicKey,
    GeminiKey,
    OpenrouterKey,
}

impl SignInWith {
    pub const ALL: [Self; 5] = [
        Self::GithubCopilot,
        Self::OpencodeAccount,
        Self::AnthropicKey,
        Self::GeminiKey,
        Self::OpenrouterKey,
    ];

    #[must_use]
    pub const fn needs_key(self) -> bool {
        matches!(
            self,
            Self::AnthropicKey | Self::GeminiKey | Self::OpenrouterKey
        )
    }

    /// Whether `program` can sign in with this.
    #[must_use]
    pub const fn fits(self, program: Program) -> bool {
        match program {
            Program::Copilot => matches!(self, Self::GithubCopilot),
            Program::Opencode => true,
            Program::ClaudeCode | Program::Codex | Program::Grok => false,
        }
    }
}

/// A page, a code or a key of one sign-in. Who holds it can take part in the sign-in, so this copy
/// is cleared from the memory after its use, and it is never in a log (LOG-007).
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(from = "String", into = "String")]
pub struct OneTime(Zeroizing<String>);

impl OneTime {
    #[must_use]
    pub fn shown(&self) -> &str {
        &self.0
    }
}

impl From<String> for OneTime {
    fn from(text: String) -> Self {
        Self(Zeroizing::new(text))
    }
}

impl From<OneTime> for String {
    fn from(text: OneTime) -> Self {
        text.0.to_string()
    }
}

impl std::fmt::Debug for OneTime {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("OneTime(..)")
    }
}

/// Whether `key` can be an API key. Its provider says later if it works.
#[must_use]
pub fn key_ok(key: &str) -> bool {
    (8..=512).contains(&key.len()) && key.bytes().all(|byte| byte.is_ascii_graphic())
}

/// How a sign-in stands. Each end has a word of its own.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "phase", rename_all = "snake_case")]
pub enum SignInPhase {
    Starting,
    /// The person approves it on the page of the vendor.
    Waiting {
        page: OneTime,
        /// The code that the person enters there; absent for a page that needs none.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        code: Option<OneTime>,
    },
    /// The vendor took it, and the runner asks the program whether it can work now.
    Checking,
    SignedIn,
    /// The program was signed in before, so nothing started.
    AlreadySignedIn,
    /// The sign-in worked, and the program offers no model with it.
    NoModels,
    Cancelled,
    Expired,
    /// The vendor did not get the approval of the person.
    Refused,
    Failed,
}

impl SignInPhase {
    /// Whether nothing of this sign-in runs any more.
    #[must_use]
    pub const fn ended(&self) -> bool {
        !matches!(self, Self::Starting | Self::Waiting { .. } | Self::Checking)
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SignInRow {
    pub program: Program,
    pub with: SignInWith,
    #[serde(flatten)]
    pub phase: SignInPhase,
}

#[cfg(test)]
mod tests;
