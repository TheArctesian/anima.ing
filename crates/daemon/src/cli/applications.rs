//! The arguments of `anima-daemon applications` (task H32).

use super::CliError;

/// What `anima-daemon applications` does (task H32).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Applications {
    /// `on` or `off`. With `--dialog`, the window of the system asks for the password and one word
    /// on standard output gives the result (the desktop application).
    Turn { on: bool, dialog: bool },
    /// `setup`: `on` in the setup of a new node, where Enter is yes.
    SetUp,
    /// `setup --user <uid>`: as [`Self::SetUp`] with no question, by root of a server for that user.
    SetUpFor(u32),
    /// `state`: `on` or `off` on standard output.
    State,
}

pub(super) fn applications(
    mut args: impl Iterator<Item = String>,
) -> Result<Applications, CliError> {
    let first = args.next();
    let rest = (args.next(), args.next());
    let on = match first.as_deref() {
        Some("state") if rest == (None, None) => return Ok(Applications::State),
        Some("setup") if rest == (None, None) => return Ok(Applications::SetUp),
        Some("setup") => {
            let uid = match (&rest, args.next()) {
                ((Some(flag), Some(uid)), None) if flag == "--user" => uid.parse().ok(),
                _ => None,
            };
            return uid
                .filter(|uid| *uid != 0)
                .map(Applications::SetUpFor)
                .ok_or(CliError::Usage);
        }
        Some("on") => true,
        Some("off") => false,
        _ => return Err(CliError::Usage),
    };
    match rest {
        (None, None) => Ok(Applications::Turn { on, dialog: false }),
        (Some(flag), None) if flag == "--dialog" => Ok(Applications::Turn { on, dialog: true }),
        _ => Err(CliError::Usage),
    }
}
