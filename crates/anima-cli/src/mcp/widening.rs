//! Only a person widens an agent's permissions; a change toward `off` is made anywhere (MCP-014).

use super::catalogue::Kind;
use super::permissions::{Permissions, State};
use super::tools::Entry;
use crate::failure::Failure;

/// A kind's default and the switch of MCP-025 count too, because tools added later take them.
#[must_use]
pub fn widens(before: &Permissions, after: &Permissions, catalogue: &[Entry]) -> bool {
    let tool = catalogue
        .iter()
        .any(|entry| after.state(entry) < before.state(entry));
    let default = [Kind::Read, Kind::Change]
        .into_iter()
        .any(|kind| default(after, kind) < default(before, kind));
    // A state that a newer version saved, for a tool that this one does not know.
    let unknown = (before.tools.iter())
        .filter(|(name, _)| !catalogue.iter().any(|entry| entry.name == name.as_str()))
        .any(|(name, state)| after.tools.get(name).unwrap_or(&State::BUILT_IN) < state);
    let switch = before.ask_destructive && !after.ask_destructive;
    tool || unknown || default || switch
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
    saved.unwrap_or(State::BUILT_IN)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mcp::catalogue::ToolSet;
    use crate::mcp::permissions::Scope;
    use crate::mcp::tools::catalogue;

    const DELETE: &str = "anima_check_delete";
    const READ: &str = "anima_vpn_status";

    /// From change tools off, as `--read-only` saves them.
    fn after(change: impl Fn(&mut Permissions)) -> (Permissions, Permissions) {
        let before = Permissions {
            change: Some(State::Off),
            ..Permissions::default()
        };
        let mut after = before.clone();
        change(&mut after);
        (before, after)
    }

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
        let mut before = Permissions {
            change: Some(State::Off),
            ..Permissions::default()
        };
        for entry in &catalogue {
            before.choose(entry.name, State::Off);
        }
        let mut after = before.clone();
        after.change = Some(State::Ask);
        assert!(widens(&before, &after, &catalogue));
        after.change = Some(State::Off);
        assert!(!widens(&before, &after, &catalogue));
    }

    #[test]
    fn mcp_014_f4_the_command_forms_widen_or_narrow_as_expected() {
        let catalogue = catalogue();
        let checks = Scope {
            set: Some(ToolSet::Checks),
            kind: None,
        };
        let reads = Scope {
            set: None,
            kind: Some(Kind::Read),
        };
        let (before, all) = after(|p| p.choose_all(State::Allow, Scope::default(), &catalogue));
        assert!(widens(&before, &all, &catalogue), "--allow-all");
        let (before, set) = after(|p| p.choose_all(State::Ask, checks, &catalogue));
        assert!(
            widens(&before, &set, &catalogue),
            "--ask-all --toolset checks"
        );
        let (before, same) = after(|p| p.choose_all(State::Allow, reads, &catalogue));
        assert!(
            !widens(&before, &same, &catalogue),
            "read tools are allowed already"
        );
        let (before, off) = after(|p| p.choose(READ, State::Off));
        assert!(!widens(&before, &off, &catalogue), "--off");
        assert!(widens(&off, &before, &catalogue), "reset after --off");
    }

    #[test]
    fn mcp_014_turning_the_switch_off_widens_and_turning_it_on_does_not() {
        let before = Permissions {
            ask_destructive: true,
            change: Some(State::Off),
            ..Permissions::default()
        };
        let after = Permissions {
            ask_destructive: false,
            ..before.clone()
        };
        assert!(widens(&before, &after, &catalogue()));
        assert!(!widens(&after, &before, &catalogue()));
    }

    #[test]
    fn mcp_014_a_reset_that_turns_change_tools_back_on_widens() {
        let (limited, reset) = after(|p| *p = Permissions::default());
        assert!(widens(&limited, &reset, &catalogue()));
        assert!(!widens(&reset, &limited, &catalogue()));
    }

    #[test]
    fn mcp_014_a_reset_that_forgets_a_tool_of_a_newer_version_widens() {
        let mut before = Permissions::default();
        before.choose("anima_later_delete", State::Off);
        assert!(widens(&before, &Permissions::default(), &catalogue()));
        assert!(!widens(&before, &before.clone(), &catalogue()));
    }
}
