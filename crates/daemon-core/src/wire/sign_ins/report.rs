//! The member `signIns` of a `Batch` and of the hub's `Accepted` (K8 Section 14.2): the sign-in
//! state of each agent program of the node, from its status command, and whether the switch at
//! the machine permits a copy. No account, address, path or token.

use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};

/// The most rows one report holds (K8 Section 14.2).
pub const MOST_SIGN_IN_PROGRAMS: usize = 4;

const MAX_REVISION: i64 = (1 << 53) - 1;
const MAX_PROGRAM_BYTES: usize = 32;

/// The `signIns` member of a `Batch`: the whole list of the node, with a revision that only grows.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SignIns {
    pub revision: i64,
    pub programs: Vec<SignInReport>,
}

/// One program of the node. `program` is text, so that the hub can drop a program it does not
/// know and keep the rest of the batch.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SignInReport {
    pub program: String,
    pub state: SignInState,
    pub copy: SignInCopySwitch,
}

/// The sign-in state that the exit code of the status command of BOT-022 gives.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SignInState {
    SignedIn,
    SignedOut,
    /// Not installed, no end in 10 seconds, or an exit code with no meaning: never a sign-out.
    Unknown,
}

/// Whether the node gives a copy of the sign-in of the program (K8 Section 14.1).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SignInCopySwitch {
    /// The switch at the machine names the program, and the platform keeps it in a file.
    Permitted,
    /// The switch at the machine does not name the program.
    Off,
    /// Claude Code on macOS (the Keychain), or a daemon of the system unit.
    Unsupported,
}

/// The `signIns` member of the hub's `Accepted`: the revision the hub holds now.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SignInsReceipt {
    pub revision: i64,
}

impl SignIns {
    /// K8 Section 14.2: a revision of 1 to 2⁵³ − 1, at most [`MOST_SIGN_IN_PROGRAMS`] rows, each
    /// with a program word, no two of one program.
    #[must_use]
    pub fn fits(&self) -> bool {
        let mut seen = BTreeSet::new();
        (1..=MAX_REVISION).contains(&self.revision)
            && self.programs.len() <= MOST_SIGN_IN_PROGRAMS
            && self
                .programs
                .iter()
                .all(|row| is_program_word(&row.program) && seen.insert(row.program.as_str()))
    }
}

/// A word that can name a program: 1 to 32 bytes of `a` to `z` and `_`. A word that the hub does
/// not know fits, and the hub drops its row.
#[must_use]
pub fn is_program_word(word: &str) -> bool {
    (1..=MAX_PROGRAM_BYTES).contains(&word.len())
        && word
            .bytes()
            .all(|byte| byte.is_ascii_lowercase() || byte == b'_')
}
