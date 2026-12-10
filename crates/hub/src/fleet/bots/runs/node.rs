//! A run on a node (THR-264; K10 Section 6.5): the hub queues an unattended start in the folder
//! that the node offered, through the remote start of `agent_threads`, as the hub (OD-THR150 B).
//! The node clones nothing and gets no token: the run works in the folder of the node with the
//! sign-in of the node. Each round reads the receipt of the launch: it names the thread when the
//! node bound one, and the active run ends when the launch ended.

use chrono::{DateTime, Utc};
use uuid::Uuid;

use crate::ids::BotTriggerId;

use super::super::{
    Error,
    events::Mark,
    model::{Bot, Place, Program},
    schedule::Start as NodeStart,
    store::{self, runs as stored},
    trail::{self, HUB_CLIENT},
};
use super::{
    Starter, audit, choice, given,
    reply::{self, Ended},
};
use crate::fleet::{
    agent_threads::remote::{self, Owner, Pair},
    events::Operator,
};

const fn remote_program(program: Program) -> remote::Program {
    match program {
        Program::ClaudeCode => remote::Program::ClaudeCode,
        Program::Codex => remote::Program::Codex,
    }
}

/// Starts the oldest waiting trigger of `bot` on its node when the node takes it. Returns whether
/// a run started.
///
/// # Errors
/// `Database`, `Unreadable` or `Audit`.
pub(super) async fn start(starter: &Starter, bot: &Bot, now: DateTime<Utc>) -> Result<bool, Error> {
    let running = &starter.running;
    let Place::Node { device, folder } = &bot.definition.place else {
        return Ok(false);
    };
    let program = bot.definition.program;
    let asked = NodeStart {
        project: bot.definition.project,
        folder,
        program,
    };
    match running.nodes.node(*device, asked).await {
        Ok(node) if choice::node_takes(node) => {}
        _ => return Ok(false),
    }
    let Some(picked) = given::pick(running, bot).await? else {
        return Ok(false);
    };
    let Some(random) = (running.random)() else {
        return Ok(false);
    };
    let mark = Mark::new(random);
    let Some(prompt) = given::prompt(bot, &picked, &mark, remote::valid_prompt) else {
        return Ok(false);
    };
    launch(starter, bot, (picked.trigger.id, prompt), now).await
}

/// Queues the launch of `trigger` on the node of `bot`, in one transaction with the bot locked:
/// the active run, the trigger moved to `started` and `bot.run`. Returns whether it was queued.
async fn launch(
    starter: &Starter,
    bot: &Bot,
    (trigger, prompt): (BotTriggerId, String),
    now: DateTime<Utc>,
) -> Result<bool, Error> {
    let running = &starter.running;
    let Place::Node { device, folder } = &bot.definition.place else {
        return Ok(false);
    };
    let launch = Uuid::now_v7();
    let mut tx = running.pool.begin().await?;
    match store::get(&mut tx, bot.id, true).await? {
        Some(locked)
            if choice::may_start(&locked) && locked.definition.place == bot.definition.place => {}
        _ => return Ok(false),
    }
    if !stored::claim(&mut tx, bot.id, launch).await?
        || !stored::started(&mut tx, trigger, Some(launch)).await?
    {
        return Ok(false);
    }
    audit(running, &mut tx, trail::ran(bot, launch, trigger), now).await?;
    let Ok(account) = remote::operator(&mut tx).await else {
        return Ok(false);
    };
    let owner = Owner {
        account,
        device: (*device).into(),
    };
    let request = remote::Start {
        launch,
        pair: Pair {
            project: bot.definition.project.into(),
            folder: folder.clone(),
            program: remote_program(bot.definition.program),
        },
        access: "full_access".to_owned(),
        prompt,
        resume: None,
        unattended: true,
    };
    let actor = ((Operator::hub(), HUB_CLIENT), &starter.pace);
    if remote::start(&running.pool, owner, request, actor)
        .await
        .is_err()
    {
        return Ok(false);
    }
    tx.commit().await?;
    Ok(true)
}

/// Reads the receipt of the launch `run` of `bot`: names its thread on the trigger when the node
/// bound one, and clears the active run when the launch ended; the call that cleared it posts the
/// reply of a bound thread (THR-270). Returns whether it ended.
///
/// # Errors
/// `Database`.
pub(super) async fn settle(starter: &Starter, bot: &Bot, run: Uuid) -> Result<bool, Error> {
    let pool = &starter.running.pool;
    let Ok(account) = remote::operator(&mut *pool.acquire().await?).await else {
        return Ok(false);
    };
    let receipt = match remote::launch_receipt(pool, account, run).await {
        Ok(receipt) => receipt,
        Err(remote::Error::Refused("LAUNCH_UNKNOWN")) => {
            return stored::release(pool, bot.id, run).await;
        }
        Err(_) => return Ok(false),
    };
    if let Some(thread) = receipt.thread {
        stored::bind_thread(pool, run, thread).await?;
    }
    if !choice::ended_on_node(receipt.state, receipt.binding) {
        return Ok(false);
    }
    let released = stored::release(pool, bot.id, run).await?;
    if let (true, Some(thread), Place::Node { device, .. }) =
        (released, receipt.thread, &bot.definition.place)
    {
        let ended = Ended {
            bot: bot.id,
            run,
            thread,
            device: Some(*device),
        };
        reply::post(&starter.running, ended).await;
    }
    Ok(released)
}
