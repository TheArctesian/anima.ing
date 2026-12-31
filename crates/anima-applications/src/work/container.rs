//! `container_action` (contract K10 Section 6.4.6): one container that Section 6.4.3 lets the type reach.

use crate::{
    Action, Inventory, Paths, Plan, Records, Refusal, Settings, Step,
    inventory::{is_installed, reached},
};

/// The plan of `container_action`.
///
/// # Errors
/// The refusals of Section 6.4.3 and `start_not_permitted`.
pub(crate) fn action_plan(
    id: &str,
    action: Action,
    (settings, paths): (&Settings, &Paths),
    (inventory, records): (&Inventory, &Records),
) -> Result<Plan, Refusal> {
    let container = reached(id, settings, inventory, records)?;
    // A restart of a container that does not run starts it, so it has the rule of a start.
    let starts = match action {
        Action::Start => true,
        Action::Restart => !container.running,
        Action::Stop => false,
    };
    if starts && !is_installed(container, records) && !container.restarts {
        return Err(Refusal::StartNotPermitted);
    }
    let verb = match action {
        Action::Start => "start",
        Action::Stop => "stop",
        Action::Restart => "restart",
    };
    let command = paths.docker(&["container", verb], &[&container.id]);
    Ok(Plan {
        steps: vec![Step::Run(command)],
    })
}
