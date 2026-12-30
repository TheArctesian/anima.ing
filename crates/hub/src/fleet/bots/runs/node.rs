//! A run on a node (THR-264; K10 Section 6.5): the hub queues an unattended start in the folder
//! that the node offered, through the remote start of `agent_threads`, as the hub (OD-THR150 B).
//! The node clones nothing and gets no token: the run works in the folder of the node with the
//! sign-in of the node. Each round reads the launch: it names the thread when the node bound one,
//! and the active run ends when the launch ended or the last turn of the thread did (THR-265).

use chrono::{DateTime, Utc};
use uuid::Uuid;

use crate::ids::{BotTriggerId, DeviceId};

use super::super::{
    Error,
    events::Mark,
    model::{Bot, Program, Reason, RunReason, RunResult},
    schedule::Start as NodeStart,
    store::{
        self,
        active_run::{self, Claim},
        runs as stored,
    },
    trail::{self, HUB_CLIENT},
};
use super::anywhere::Queued;
use super::{
    Starter, audit, choice, end,
    ending::{self, Facts},
    given,
    reply::{self, Ended},
};
use crate::fleet::{
    agent_threads::{
        self,
        remote::{self, Owner, Pair},
    },
    events::Operator,
};

const fn remote_program(program: Program) -> remote::Program {
    match program {
        Program::ClaudeCode => remote::Program::ClaudeCode,
        Program::Codex => remote::Program::Codex,
    }
}

/// A launch that the hub is about to queue: the node, its folder, the trigger and the prompt.
struct Planned<'a> {
    launch: Uuid,
    /// The run leads a workstream, and has its binding.
    leads: bool,
    device: DeviceId,
    folder: &'a str,
    trigger: BotTriggerId,
    prompt: String,
}

/// Starts the oldest waiting trigger of `bot` on `device`, in `folder`, when the node takes it:
/// the node of the bot, or the node that the hub picked for a bot on any device (THR-291).
/// Returns whether a run started.
///
/// # Errors
/// `Database`, `Unreadable` or `Audit`.
pub(super) async fn start(
    starter: &Starter,
    bot: &Bot,
    (device, folder): (DeviceId, &str),
    now: DateTime<Utc>,
) -> Result<bool, Error> {
    let running = &starter.running;
    let program = bot.definition.program;
    let asked = NodeStart {
        project: bot.definition.project,
        folder,
        program,
    };
    match running.nodes.node(device, asked).await {
        Ok(node) if choice::node_takes(node) => {}
        _ => return Ok(false),
    }
    let Some(picked) = given::pick(running, bot).await? else {
        return Ok(false);
    };
    let Some(random) = (running.random)() else {
        return Ok(false);
    };
    let run = Uuid::now_v7();
    let prompt = match picked.lead {
        Some(cause) => lead_prompt(starter, bot, (&picked, cause), (run, device)).await?,
        None => given::prompt(bot, &picked, &Mark::new(random), remote::valid_prompt),
    };
    let leads = picked.lead.is_some();
    let queued = match prompt {
        Some(prompt) => {
            let planned = Planned {
                launch: run,
                leads,
                device,
                folder,
                trigger: picked.trigger.id,
                prompt,
            };
            launch(starter, bot, planned, now).await
        }
        None => Ok(Queued::No),
    };
    // Only when no launch exists for sure: one that a computer can see keeps its binding (WKS-050).
    if leads && matches!(queued, Ok(Queued::No)) {
        running.leads.unbind(run).await;
    }
    Ok(queued? == Queued::Yes)
}

/// Binds `run` to the workstream that it leads, before the computer can see it, and gives its prompt
/// (WKS-050); `None` when it cannot start now. A computer that cannot give the tools gets no lead.
async fn lead_prompt(
    starter: &Starter,
    bot: &Bot,
    (picked, cause): (&given::Picked, given::LeadCause),
    (run, device): (Uuid, DeviceId),
) -> Result<Option<String>, Error> {
    let running = &starter.running;
    let Ok(gives) = running.nodes.gives_lead_tools(device).await else {
        return Ok(None);
    };
    let (ready, outdated) = (Reason::RunnerNotReady, Reason::ComputerOutdated);
    let change = if gives {
        (outdated, ready)
    } else {
        (ready, outdated)
    };
    stored::rewait(&running.pool, bot.id, change).await?;
    if !gives {
        return Ok(None);
    }
    Ok(match running.leads.bind(run, bot.id, cause).await {
        Ok(given::Led::Leads { text }) => {
            given::lead_prompt(bot, picked, &text, remote::valid_prompt)
        }
        _ => None,
    })
}

pub(super) fn request(bot: &Bot, launch: Uuid, folder: &str, prompt: String) -> remote::Start {
    remote::Start {
        files: None,
        launch,
        pair: Pair {
            project: bot.definition.project.into(),
            folder: folder.to_owned(),
            program: remote_program(bot.definition.program),
        },
        access: if bot.definition.local_model.is_some() {
            "local_ask"
        } else {
            "full_access"
        }
        .to_owned(),
        prompt,
        shared_source: None,
        local_model: bot.definition.local_model.clone(),
        resume: None,
        unattended: true,
    }
}

/// Queues the launch of `planned` for `bot`, in one transaction with the bot locked: the active
/// run on its node, the trigger moved to `started` and `bot.run`. `Unknown` when
/// the launch can exist and its record does not.
async fn launch(
    starter: &Starter,
    bot: &Bot,
    planned: Planned<'_>,
    now: DateTime<Utc>,
) -> Result<Queued, Error> {
    let running = &starter.running;
    let Planned {
        launch,
        leads,
        device,
        folder,
        trigger,
        prompt,
    } = planned;
    let mut tx = running.pool.begin().await?;
    // Before the lock of the bot: a wake locks the workstream first too.
    if leads && running.leads.started(&mut tx, launch).await.is_err() {
        return Ok(Queued::No);
    }
    match store::get(&mut tx, bot.id, true).await? {
        Some(locked) if choice::may_start(&locked) && locked.definition == bot.definition => {}
        _ => return Ok(Queued::No),
    }
    let claim = Claim {
        bot: bot.id,
        run: launch,
        trigger,
        device: Some(device),
    };
    if !active_run::claim(&mut tx, claim, now).await?
        || !stored::started(&mut tx, trigger, Some(launch)).await?
    {
        return Ok(Queued::No);
    }
    let Ok(account) = remote::operator(&mut tx).await else {
        return Ok(Queued::No);
    };
    let owner = Owner {
        account,
        device: device.into(),
    };
    let request = request(bot, launch, folder, prompt);
    let actor = ((Operator::hub(), HUB_CLIENT), &starter.pace);
    match remote::start(&running.pool, owner, request, actor).await {
        Ok(_) => {}
        Err(remote::Error::Database(error)) => return Ok(unknown(&error.into())),
        Err(_) => return Ok(Queued::No),
    }
    // After the start: it has a transaction of its own, and an audit entry holds the lock of the
    // audit chain until its transaction ends.
    let audited = audit(running, &mut tx, trail::ran(bot, launch, trigger), now).await;
    let recorded = match audited {
        Ok(()) => tx.commit().await.map_err(Error::from),
        Err(error) => Err(error),
    };
    Ok(match recorded {
        Ok(()) => Queued::Yes,
        Err(error) => unknown(&error),
    })
}

/// The launch can exist, and the hub has no record of its run: the log says it.
fn unknown(error: &Error) -> Queued {
    tracing::warn!(job = "bot_runs", %error, "a launch can be queued with no record of its run");
    Queued::Unknown
}

/// Reads the launch `run` of `bot` on `device`: names its thread on the trigger when the node bound
/// one, and clears the active run when the launch ended or the work of its thread is over
/// (THR-265), with the result of the last turn (THR-296). The call that cleared it posts the reply
/// of a last turn that succeeded (THR-270).
/// Returns whether it ended.
///
/// # Errors
/// `Database`.
pub(super) async fn settle(
    starter: &Starter,
    bot: &Bot,
    (run, device): (Uuid, DeviceId),
    now: DateTime<Utc>,
) -> Result<bool, Error> {
    let pool = &starter.running.pool;
    let Ok(account) = remote::operator(&mut *pool.acquire().await?).await else {
        return Ok(false);
    };
    let receipt = match remote::launch_receipt(pool, account, run).await {
        Ok(receipt) => receipt,
        Err(remote::Error::Refused("LAUNCH_UNKNOWN")) => {
            return end(
                &starter.running,
                (bot.id, run),
                RunReason::LaunchUnknown,
                now,
            )
            .await;
        }
        Err(_) => return Ok(false),
    };
    // The receipt of a thread that ended names no thread: the launch still holds it.
    let thread = remote::launch_thread(pool, account, run).await?;
    let turn = match thread {
        Some(thread) => {
            active_run::bind_thread(pool, run, thread).await?;
            agent_threads::last_turn(pool, thread, device).await?
        }
        None => None,
    };
    // A computer that claimed it and went away does not hold the bot for ever.
    let expired = thread.is_none() && remote::never_dispatched(pool, account, run).await?;
    if !expired
        && !choice::ended_on_node(receipt.state, receipt.binding)
        && !turn.as_ref().is_some_and(choice::over)
    {
        return Ok(false);
    }
    // While this fails the run stays active, so the next round tries again.
    if remote::never_ran(pool, account, run).await?
        && starter.running.leads.lost(run).await.is_err()
    {
        return Ok(false);
    }
    let reason = if expired {
        RunReason::NotStarted
    } else {
        ending::reason(Facts::NodeEnded {
            state: receipt.state,
            cause: receipt.cause,
            turn: turn.as_ref(),
        })
    };
    let released = end(&starter.running, (bot.id, run), reason, now).await?;
    let succeeded = reason.result() == RunResult::Succeeded;
    if let (true, true, Some(thread)) = (released, succeeded, thread) {
        let ended = Ended {
            bot: bot.id,
            run,
            thread,
            device: Some(device),
        };
        reply::post(&starter.running, ended).await;
    }
    Ok(released)
}

#[test]
fn local_bot_always_requests_a_fresh_unattended_launch_with_supervised_tools() {
    let mut bot = crate::fleet::bots::tests::bot();
    let make = |bot: &Bot| request(bot, Uuid::now_v7(), "/repo", "Test".to_owned());
    assert_eq!(make(&bot).access, "full_access");
    for model in ["@lmstudio/demo", "@local/8080/org/model"] {
        bot.definition.local_model = Some(model.to_owned());
        let start = make(&bot);
        assert_eq!(start.access, "local_ask");
        assert_eq!(start.local_model, bot.definition.local_model);
        assert!(start.unattended && start.resume.is_none());
    }
}
