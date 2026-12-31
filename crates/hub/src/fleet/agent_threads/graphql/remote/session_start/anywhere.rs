//! `startAgentSession` on any device (THR-291, task TH221): the hub picks the least busy machine
//! that can take the start, of the runner of the hub and the nodes that offer a folder of the
//! project for the program, and the start goes on as a start on that machine, with its gates. A
//! session has no last run, so a tie of the load goes to the hub, then to the lowest device ID.
//! A retry with the same launch ID goes to the machine of the first start, so that a retry never
//! starts a second session.

use async_graphql::{Context, ID, Result};
use uuid::Uuid;

use super::{AgentSessionStartInput, Pair, field, program_of, project, refusal, remote, uuid};
use crate::{
    api_errors::{ErrorCode, coded, internal, pool, schema_dependency},
    config::Config,
    fleet::agent_threads::{
        self, HubPlace,
        any_device::{self, Candidate, Machine},
        remote::hub::{self, HubServed},
        terms,
    },
    ids::DeviceId,
};

/// The sentence of K1 when no machine can take the start.
const NO_MACHINE: &str = "No machine can take this session now.";

/// `input` with the machine that the hub picked in place of `anyDevice`.
///
/// # Errors
/// `VALIDATION` with a device, a folder or a session to continue; `UNAVAILABLE` when no machine
/// can take the start; `INTERNAL` when the store fails.
pub(super) async fn placed(
    ctx: &Context<'_>,
    account: Uuid,
    input: AgentSessionStartInput,
) -> Result<AgentSessionStartInput> {
    if input.device.is_some() || input.folder.is_some() {
        return Err(field(
            "anyDevice",
            "Choose any device, or a node and its folder: not both.",
        ));
    }
    if input.continues.is_some() {
        return Err(field(
            "continues",
            "Continue a session on its node: leave out anyDevice.",
        ));
    }
    let db = pool(ctx)?;
    let prior = remote::launch_place(db, account, uuid(&input.launch)?)
        .await
        .map_err(|error| refusal(&error))?;
    let machine = match prior {
        Some(None) => Machine::Hub,
        Some(Some((device, folder))) => Machine::Node {
            device: device.into(),
            folder,
        },
        None => pick(ctx, account, &input)
            .await?
            .ok_or_else(|| coded(NO_MACHINE, ErrorCode::Unavailable))?,
    };
    Ok(match machine {
        Machine::Hub => AgentSessionStartInput {
            any_device: false,
            ..input
        },
        Machine::Node { device, folder } => AgentSessionStartInput {
            any_device: false,
            device: Some(ID(device.to_string())),
            folder: Some(folder),
            // The profile of that computer applies there (R-784).
            account: None,
            ..input
        },
    })
}

/// The machine for a new start of `input`, or `None` when no machine can take it.
async fn pick(
    ctx: &Context<'_>,
    account: Uuid,
    input: &AgentSessionStartInput,
) -> Result<Option<Machine>> {
    let db = pool(ctx)?;
    let pair = Pair {
        project: project(db, &input.project).await?,
        folder: String::new(),
        program: program_of(input.program),
    };
    let mut candidates = Vec::new();
    let named = input.account.as_ref().map(uuid).transpose()?;
    if let Some(load) = hub_load(ctx, &pair, named).await? {
        candidates.push(Candidate {
            machine: Machine::Hub,
            can_take: true,
            load,
            last_run: None,
        });
    }
    let nodes = agent_threads::offering_nodes(db, account, &pair)
        .await
        .map_err(|error| refusal(&error))?;
    let devices: Vec<DeviceId> = nodes.iter().map(|(device, _)| *device).collect();
    let loads = agent_threads::active_threads(db, &devices)
        .await
        .map_err(internal)?;
    for (device, folder) in nodes {
        let can_take = remote::takes_work_now(db, device.into())
            .await
            .map_err(|error| refusal(&error))?;
        candidates.push(Candidate {
            load: loads.get(&device).copied().unwrap_or(0),
            machine: Machine::Node { device, folder },
            can_take,
            last_run: None,
        });
    }
    let confirmed = confirmed(db, &candidates, pair.program).await?;
    Ok(any_device::pick(&confirmed)
        .or_else(|| any_device::pick(&candidates))
        .cloned())
}

/// The candidates on which a person confirmed the terms of `program`: they go first, so that a
/// start waits for a person only when it must (THR-233).
async fn confirmed(
    db: &sqlx::PgPool,
    candidates: &[Candidate],
    program: remote::Program,
) -> Result<Vec<Candidate>> {
    let mut kept = Vec::new();
    for candidate in candidates {
        let device = match &candidate.machine {
            Machine::Hub => None,
            Machine::Node { device, .. } => Some(*device),
        };
        if terms::confirmed(db, device, program.into())
            .await
            .map_err(internal)?
        {
            kept.push(candidate.clone());
        }
    }
    Ok(kept)
}

/// The load of the runner of the hub when it can take the start; `None` on a one-click hub, whose
/// node is one of the nodes, and when the runner cannot take it.
async fn hub_load(ctx: &Context<'_>, pair: &Pair, account: Option<Uuid>) -> Result<Option<u32>> {
    let daemon = schema_dependency::<std::sync::Arc<Config>>(ctx)?
        .this_computer_daemon
        .clone();
    let served = hub::hub_served(pool(ctx)?, daemon.as_deref())
        .await
        .map_err(internal)?;
    if served != HubServed::Runner {
        return Ok(None);
    }
    let Some(runner) = ctx.data_opt::<HubPlace>().and_then(HubPlace::get) else {
        return Ok(None);
    };
    Ok(runner.load(pair.program, account).await)
}
