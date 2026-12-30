//! Only a person widens an agent's permissions; a change toward `off` is made anywhere (MCP-014).

use super::catalogue::Kind;
use super::permissions::{Permissions, State};
use super::tools::Entry;
use crate::failure::Failure;

/// A kind's default counts too, because tools added later take it.
#[must_use]
pub fn widens(before: &Permissions, after: &Permissions, catalogue: &[Entry]) -> bool {
    let tool = catalogue.iter().any(|entry| {
        let kind = entry.kind();
        after.state(entry.name, kind) < before.state(entry.name, kind)
    });
    let default = [Kind::Read, Kind::Change]
        .into_iter()
        .any(|kind| default(after, kind) < default(before, kind));
    tool || default
}

/// `--yes` has no say here.
///
/// # Errors
/// [`Failure::Usage`] (exit 2) for a widening without a terminal on standard input.
pub fn by_a_person(
    stdin_terminal: bool,
    before: &Permissions,
    after: &Permissions,
    catalogue: &[Entry],
) -> Result<(), Failure> {
    if stdin_terminal || !widens(before, after, catalogue) {
        return Ok(());
    }
    Err(Failure::Usage {
        message: "This change gives an MCP agent more access (a tool or a default moves toward \
                  allow), so a person must make it: at a terminal, or in the Anima.ing desktop \
                  app's Settings. Standard input is not a terminal, and --yes does not change \
                  that. Changes toward off work anywhere."
            .to_owned(),
        hint: None,
    })
}

fn default(permissions: &Permissions, kind: Kind) -> State {
    let saved = match kind {
        Kind::Read => permissions.read,
        Kind::Change => permissions.change,
    };
    saved.unwrap_or_else(|| State::built_in(kind))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mcp::tools::catalogue;

    const DELETE: &str = "anima_check_delete";

    #[test]
    fn mcp_014_f4_each_move_toward_allow_widens() {
        let catalogue = catalogue();
        for (from, to) in [
            (State::Off, State::Ask),
            (State::Off, State::Allow),
            (State::Ask, State::Allow),
        ] {
            let mut before = Permissions::default();
            before.choose(DELETE, from);
            let mut after = before.clone();
            after.choose(DELETE, to);
            assert!(widens(&before, &after, &catalogue), "{from:?} to {to:?}");
            assert!(!widens(&after, &before, &catalogue), "{to:?} to {from:?}");
        }
    }

    #[test]
    fn mcp_014_f4_a_kind_default_toward_allow_widens_even_with_every_tool_chosen() {
        let catalogue = catalogue();
        let mut before = Permissions::default();
        for entry in &catalogue {
            before.choose(entry.name, State::Off);
        }
        let mut after = before.clone();
        after.change = Some(State::Ask);
        assert!(widens(&before, &after, &catalogue));
        after.change = Some(State::Off);
        assert!(!widens(&before, &after, &catalogue));
    }
}
