//! Validate the target and prepare the agent and its private relay before the final dispatch check.
use super::{Order, Shared, Store, locked, relay};
use crate::{
    readers::agent_sessions::user_home,
    threads::{commands::marked, program::Start},
};
use agent_threads::drive::{Launch, Program};
use std::{path::PathBuf, sync::Mutex};

pub(super) async fn prepare(
    shared: &Mutex<Shared>,
    store: &Store,
    order: &Order,
) -> Option<(tokio::process::Command, PathBuf, Option<relay::Lease>)> {
    let saved = store.reservation(&order.request).ok()?;
    let parameters = saved.parameters();
    if !available(shared, order)
        || !matches!(parameters.program, Program::ClaudeCode | Program::Codex)
    {
        return None;
    }
    if !server_fits(order, parameters) {
        return None;
    }
    let user = user_home(|name| {
        order
            .env
            .iter()
            .find(|(key, _)| key == name)
            .map(|(_, value)| value.clone())
    })?;
    let invocation = Launch {
        program: parameters.program,
        path: PathBuf::from(&order.program),
        mode: order.mode,
        model: None,
        effort: None,
        session: parameters.session_start(order.request.runner)?,
        mcp_config: order.mcp_config.clone(),
    }
    .invocation()
    .ok()?;
    let program = invocation.program.to_str()?;
    let env = marked(order.env.clone(), &order.request.runner.to_string());
    let start = Start {
        program,
        args: &invocation.args,
        env: &env,
        folder: parameters.folder.to_str()?,
    };
    // A one-click hub on this computer: the run starts behind its wall, or not at all (R-782).
    let wall = crate::threads::program::wall_of(shared).ok()?;
    if !start.fits() || !parameters.permitted_route() {
        return None;
    }
    let Some(model) = parameters.local_model.as_ref() else {
        return Some((start.command(wall.as_ref()), user, None));
    };
    relay::permitted(parameters.program, &start, true)
        .await
        .ok()?;
    let lease = relay::Lease::local(
        &order.request.runner.to_string(),
        "http://127.0.0.1:1",
        model.clone(),
        parameters.program,
    )
    .await
    .ok()?;
    let command = lease
        .command(parameters.program, &start, wall.as_ref())
        .ok()?;
    Some((command, user, Some(lease)))
}

fn available(shared: &Mutex<Shared>, order: &Order) -> bool {
    let state = locked(shared);
    !state.draining
        && !state.closing
        && state.remote_child.is_none()
        && !state
            .threads
            .contains_key(&order.request.runner.to_string())
}

/// A lead never starts with no tools, and no other thread gets a server. Codex gets its server on
/// `thread/start`, so its start names none.
fn server_fits(order: &Order, parameters: &crate::remote_code::wire::LaunchParameters) -> bool {
    let needs = parameters.tools.is_some() && parameters.program == Program::ClaudeCode;
    order.mcp_config.is_some() == needs
}

#[cfg(test)]
mod tests;
