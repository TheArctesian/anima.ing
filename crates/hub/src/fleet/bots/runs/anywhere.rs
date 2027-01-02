//! A run of a bot on any device (THR-291, task TH221). Each round the hub reads the facts of the
//! hub and of each node that offers a folder of the repository of the bot for its program, picks
//! the least busy machine that can take the run ([`any_device::pick`]), and starts the run there
//! through the start of a run on the hub ([`super::hub`]) or on a node ([`super::node`]), with
//! their gates. With no machine, the waiting triggers say `NO_MACHINE` and wait for a later round,
//! as a trigger of a node that is down waits.

mod piece;

use std::collections::HashMap;

use chrono::{DateTime, Utc};
use sqlx::PgPool;

pub use self::piece::{Launched, PieceStarts, Queued, Spot, System, launched, piece_prompt_fits};
use super::super::{
    Error,
    model::{Bot, Program, Reason},
    runner::on_channel,
    schedule::{Nodes, Start as NodeStart},
    store::runs as stored,
};
use super::{Starter, choice, given, hub, node};
use crate::{
    fleet::agent_threads::{
        self,
        any_device::{self, Candidate, Machine},
        remote::{self, Pair},
    },
    ids::DeviceId,
};

/// Starts the oldest waiting trigger of `bot` on the machine that the hub picks. Returns whether a
/// run started.
///
/// # Errors
/// `Database`, `Unreadable`, `Audit`, `NoHubSignIn` or `Sealing`.
pub(super) async fn start(starter: &Starter, bot: &Bot, now: DateTime<Utc>) -> Result<bool, Error> {
    let pool = &starter.running.pool;
    let candidates = candidates(starter, bot, now).await?;
    let Some(machine) = any_device::pick(&candidates).cloned() else {
        stored::rewait(pool, bot.id, (Reason::RunnerNotReady, Reason::NoMachine)).await?;
        return Ok(false);
    };
    stored::rewait(pool, bot.id, (Reason::NoMachine, Reason::RunnerNotReady)).await?;
    match machine {
        Machine::Hub => hub::start(starter, bot, now).await,
        Machine::Node { device, folder } => node::start(starter, bot, (device, &folder), now).await,
    }
}

/// The hub and each node that offers a folder for `bot`, with their facts at `now`.
async fn candidates(
    starter: &Starter,
    bot: &Bot,
    now: DateTime<Utc>,
) -> Result<Vec<Candidate>, Error> {
    let running = &starter.running;
    let program = bot.definition.program;
    let for_lead = given::next_leads(running, bot).await?;
    let last: HashMap<Option<DeviceId>, DateTime<Utc>> = stored::last_runs(&running.pool, bot.id)
        .await?
        .into_iter()
        .collect();
    let view = running.link.view();
    let hub_can_take = match choice::hub_lacks(bot, &view) {
        // The runner of the hub cannot give the tools of a lead (WKS-049).
        _ if for_lead => false,
        None => bot.hub_sign_in && starter.limited(bot, None, now).await? == Some(false),
        Some(choice::Lack::Program) => {
            running.link.ask_install(on_channel(program), now);
            false
        }
        Some(choice::Lack::Runner) => false,
    };
    let mut candidates = vec![Candidate {
        machine: Machine::Hub,
        can_take: hub_can_take,
        load: view.active_runs,
        last_run: last.get(&None).copied(),
    }];
    let nodes = if bot.definition.account.is_some() {
        // The hub holds the account, so a run waits for the hub and never moves to the sign-in of a node
        // (THR-342).
        Vec::new()
    } else {
        offering(&running.pool, bot).await?
    };
    let devices: Vec<DeviceId> = nodes.iter().map(|(device, _)| *device).collect();
    let loads = agent_threads::active_threads(&running.pool, &devices).await?;
    for (device, folder) in nodes {
        let has_tools =
            !for_lead || matches!(running.nodes.gives_lead_tools(device).await, Ok(true));
        let can_take =
            has_tools && takes(running.nodes.as_ref(), bot, (device, &folder), now).await;
        candidates.push(Candidate {
            load: loads.get(&device).copied().unwrap_or(0),
            last_run: last.get(&Some(device)).copied(),
            machine: Machine::Node { device, folder },
            can_take,
        });
    }
    Ok(candidates)
}

/// The nodes that offer a folder of the repository of `bot` for its program now; none when the
/// hub has no operator account or the offers cannot be read.
async fn offering(pool: &PgPool, bot: &Bot) -> Result<Vec<(DeviceId, String)>, Error> {
    let Ok(account) = remote::operator(&mut *pool.acquire().await?).await else {
        return Ok(Vec::new());
    };
    let pair = Pair {
        project: bot.definition.project.into(),
        folder: String::new(),
        program: match bot.definition.program {
            Program::ClaudeCode => remote::Program::ClaudeCode,
            Program::Codex => remote::Program::Codex,
        },
    };
    match agent_threads::offering_nodes(pool, account, &pair).await {
        Ok(nodes) => Ok(nodes),
        Err(error) => {
            tracing::warn!(job = "bot_runs", %error, "the offers of the nodes were not read");
            Ok(Vec::new())
        }
    }
}

/// Whether the node `device` can take a run of `bot` in `folder` at `now`: its daemon reports, both
/// switches are on, and the account of the program there is not Limited (THR-264, THR-276). A fact
/// that cannot be read counts as no.
async fn takes(
    nodes: &dyn Nodes,
    bot: &Bot,
    (device, folder): (DeviceId, &str),
    now: DateTime<Utc>,
) -> bool {
    let program = bot.definition.program;
    let asked = NodeStart {
        project: bot.definition.project,
        folder,
        program,
    };
    match nodes.node(device, asked).await {
        Ok(facts) if choice::node_takes(facts) => {}
        _ => return false,
    }
    super::limited_on(nodes, (device, program), now).await == Some(false)
}
