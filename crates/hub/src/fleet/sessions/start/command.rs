//! The one command that an SSH session runs in place of a shell (K4 Section 8.8, RA-091).

use std::fmt;

use crate::fleet::sessions::model::{FieldError, Protocol};

/// The audit entry keeps the whole text, so a longer one is refused and never cut (R-440).
pub(in crate::fleet::sessions) const MAX_COMMAND_BYTES: usize = 4096;

/// `Debug` hides the text: only the audit entry keeps it, redacted (LOG-007).
#[derive(Clone, PartialEq, Eq)]
pub struct Command(String);

impl Command {
    /// # Errors
    /// A field error for a protocol other than SSH, a blank text, a NUL, or more than
    /// [`MAX_COMMAND_BYTES`].
    pub(in crate::fleet::sessions) fn checked(
        text: String,
        protocol: Protocol,
    ) -> Result<Self, FieldError> {
        let problem = if protocol != Protocol::Ssh {
            "Only an SSH session can run a command."
        } else if text.trim().is_empty() {
            "Enter the command to run."
        } else if text.contains('\0') {
            "A command cannot hold a NUL character."
        } else if text.len() > MAX_COMMAND_BYTES {
            "A command can have at most 4096 bytes. Send a longer script on standard input, for \
             example to `sh -s`."
        } else {
            return Ok(Self(text));
        };
        Err(FieldError::new("command", problem))
    }

    pub(in crate::fleet::sessions) fn text(&self) -> &str {
        &self.0
    }
}

impl fmt::Debug for Command {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Command([hidden])")
    }
}
