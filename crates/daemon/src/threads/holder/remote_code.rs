//! Holder authority for K10 launch. The pending timed exchange belongs to one socket connection.

use std::{
    path::PathBuf,
    sync::{Arc, Mutex},
};

#[cfg(all(test, target_os = "linux", target_pointer_width = "64"))]
mod cleanup_tests;
mod pending;
use pending::keep_or_end;
pub(super) use pending::{end_pending, reap_pending, recover_stale};

use agent_threads::drive::{Launch, Program};
use tokio::time::Instant;

use super::{Shared, locked};
use crate::{
    config::home::Home,
    readers::agent_sessions::user_home,
    remote_code::{
        Store,
        broker::{Matched, Pending, Phase},
        launch::{Dispatch, LiveLease, Progress, Spawned},
        policy::{Policy, Refusal},
        wire::{DispatchRequest, NotCreated},
    },
    threads::{
        commands::{marked, start::attach},
        program::Start,
        wire::remote_code::{Start as Order, ToHolder, ToRunner},
    },
};

pub(super) struct Exchange {
    order: Box<Order>,
    pending: Pending,
    lease: Option<LiveLease>,
}

pub(super) struct PendingChild {
    request: DispatchRequest,
    child: Box<Spawned>,
    since: Instant,
    ending: bool,
}

pub(super) async fn run(
    shared: &Arc<Mutex<Shared>>,
    (exchange, generation): (&mut Option<Exchange>, u64),
    frame: ToHolder,
) {
    let Some(home) = locked(shared)
        .dir
        .parent()
        .map(|dir| Home::at(dir.to_owned()))
    else {
        return;
    };
    let store = Store::at(&home);
    let response = match frame {
        ToHolder::Open | ToHolder::Prove { .. } => return,
        ToHolder::Reserve { enrollment, claim } => home
            .read_config()
            .ok()
            .flatten()
            .filter(|config| enrollment.matches(config))
            .and_then(|config| store.reserve((config.device, &config.hub), &claim).ok())
            .map_or(ToRunner::Refused, |saved| ToRunner::Reserved {
                request: *saved.request(),
            }),
        ToHolder::Start(order) if exchange.is_none() => {
            let request = order.request;
            if let Some((pending, ask)) = Pending::begin(generation, Phase::Prepare, request) {
                *exchange = Some(Exchange {
                    order,
                    pending,
                    lease: None,
                });
                ToRunner::Ask { ask }
            } else {
                ToRunner::Refused
            }
        }
        ToHolder::Reply { reply } => {
            let Some(response) = accept_reply(shared, &home, (exchange, generation), reply).await
            else {
                return;
            };
            response
        }
        ToHolder::Close { request, cause } => {
            *exchange = None;
            close(&store, request, cause)
        }
        ToHolder::Reset { request } => {
            *exchange = None;
            ToRunner::Pending { request }
        }
        ToHolder::Recover { request } => recover(shared, &store, request).await,
        ToHolder::Start(_) => ToRunner::Refused,
    };
    if let Some(event) = response.event() {
        locked(shared).send(&event);
    }
}

async fn accept_reply(
    shared: &Arc<Mutex<Shared>>,
    home: &Home,
    (exchange, generation): (&mut Option<Exchange>, u64),
    reply: crate::remote_code::broker::Reply,
) -> Option<ToRunner> {
    let store = Store::at(home);
    if !exchange.as_ref()?.pending.matches(generation, &reply) {
        return None;
    }
    let Exchange {
        order,
        pending,
        lease,
    } = exchange.take()?;
    Some(match pending.receive(generation, reply) {
        Some(Matched::Live(lease)) => {
            let (pending, ask) = Pending::begin(generation, Phase::Authorize, order.request)?;
            *exchange = Some(Exchange {
                order,
                pending,
                lease: Some(lease),
            });
            ToRunner::Ask { ask }
        }
        Some(Matched::Authorized(grant)) => {
            launch(shared, home, order, (grant, lease.as_ref()?)).await
        }
        Some(Matched::TargetUnavailable) => close(&store, order.request, NotCreated::Refused),
        Some(Matched::Stopped(_) | Matched::Final { .. }) => {
            let cause = if lease.is_some() {
                NotCreated::Expired
            } else {
                NotCreated::Stopped
            };
            close(&store, order.request, cause)
        }
        _ => ToRunner::Pending {
            request: order.request,
        },
    })
}

fn close(store: &Store, request: DispatchRequest, cause: NotCreated) -> ToRunner {
    if matches!(store.close(&request, cause), Ok(Progress::Closed(_))) {
        ToRunner::Refused
    } else {
        ToRunner::Pending { request }
    }
}

async fn launch(
    shared: &Arc<Mutex<Shared>>,
    home: &Home,
    order: Box<Order>,
    authority: (crate::remote_code::launch::DispatchGrant, &LiveLease),
) -> ToRunner {
    let request = order.request;
    let store = Store::at(home);
    let Some((command, user)) = prepare(shared, &store, &order) else {
        return close(&store, request, NotCreated::Refused);
    };
    if !pending::reserve(shared, request) {
        return ToRunner::Pending { request };
    }
    let guard = |saved: &crate::remote_code::launch::Reservation| {
        let config = home
            .read_config()
            .ok()
            .flatten()
            .ok_or(Refusal::ThreadsOff)?;
        if !saved.enrolled_at(config.device, &config.hub) {
            return Err(Refusal::ThreadsOff);
        }
        let policy = Policy::read(home, user.clone());
        let mut targets = policy.configured_targets();
        targets.retain(|target| order.candidates.contains(target));
        policy.check_launch(saved.project(), saved.parameters(), &targets)
    };
    match store.spawn(authority, guard, (order.mode, command)) {
        Ok(Dispatch::Spawned(child)) => {
            locked(shared).remote_child = Some(PendingChild {
                request,
                child,
                since: Instant::now(),
                ending: false,
            });
            recover(shared, &store, request).await
        }
        Ok(Dispatch::NoChild(Progress::Closed(_))) => ToRunner::Refused,
        _ => ToRunner::Pending { request },
    }
}

fn prepare(
    shared: &Mutex<Shared>,
    store: &Store,
    order: &Order,
) -> Option<(tokio::process::Command, PathBuf)> {
    let saved = store.reservation(&order.request).ok()?;
    let parameters = saved.parameters();
    let state = locked(shared);
    if state.draining
        || state.closing
        || state.remote_child.is_some()
        || state
            .threads
            .contains_key(&order.request.runner.to_string())
        || !matches!(parameters.program, Program::ClaudeCode | Program::Codex)
    {
        return None;
    }
    drop(state);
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
        mcp_config: None,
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
    start.fits().then(|| (start.command(wall.as_ref()), user))
}

async fn recover(shared: &Arc<Mutex<Shared>>, store: &Store, request: DispatchRequest) -> ToRunner {
    let reserved = store.reservation(&request).ok();
    let key = request.runner.to_string();
    let pending = {
        let mut state = locked(shared);
        if let Some(slot) = state.threads.get(&key)
            && !slot.reaped
            && slot.exit.is_none()
            && let Some(process) = &slot.remote_process
            && reserved
                .as_ref()
                .is_some_and(|saved| saved.matches_process(process))
        {
            return ToRunner::Created {
                request,
                process: process.clone(),
            };
        }
        if !state
            .remote_child
            .as_ref()
            .is_some_and(|pending| pending.request == request)
        {
            return ToRunner::Pending { request };
        }
        state.remote_child.take()
    };
    let Some(mut pending) = pending else {
        return ToRunner::Pending { request };
    };
    if !pending.ending
        && reserved.is_some()
        && matches!(pending.child.record(store), Ok(Progress::Created))
    {
        match (*pending.child).into_child() {
            Ok((child, process)) => {
                if matches!(
                    attach(shared, key, child, (None, Some(process.clone()))).await,
                    crate::threads::wire::Outcome::Started { .. }
                ) {
                    pending::attached(shared);
                    return ToRunner::Created { request, process };
                }
                return ToRunner::Pending { request };
            }
            Err(child) => pending.child = child,
        }
    }
    keep_or_end(shared, pending).await;
    ToRunner::Pending { request }
}
