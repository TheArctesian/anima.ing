//! A run on the runner of the hub (K12 Sections 5.4 and 6; THR-264, THR-271, THR-275).
//!
//! The hub reads what the run needs first (the trigger and its text, the repository and a token
//! that can push to it), then, in one transaction with the bot locked, opens the copy of the
//! sign-in, sets the active run, moves the trigger to `started`, writes `bot.run` and queues the
//! frame `start`. The queue takes the frame at once or refuses it; a refusal rolls the transaction
//! back, and the trigger waits. The sign-in, the token and the prompt live in the frame only, which
//! wipes them when it is written.

use std::sync::{Arc, PoisonError};

use anima_runner_channel::{
    message::{
        Code, RunKind, StopReason,
        from_hub::{Git, RunLimits, Start, Workspace},
    },
    secret::{GitToken, Prompt},
};
use chrono::{DateTime, TimeDelta, Utc};
use uuid::Uuid;
use zeroize::Zeroizing;

use super::super::{
    Error,
    events::Mark,
    model::{Bot, Program},
    runner::{self, channel::Link, on_channel},
    store::{
        self,
        active_run::{self, Claim},
        runs as stored,
        sign_ins::Purpose,
    },
    trail,
};
use super::{
    Installs, Running, Starter, audit,
    choice::{self, Lack},
    compose::{self, HUB_PROMPT_MOST},
    follow::{self, Followed},
    forge::PushToken,
    given::{self, Picked},
};

/// The longest time of a run (K12 Section 5.4: the default of the hub, 4 hours).
pub(super) const RUN_SECONDS: u32 = 14_400;
/// The hub asks for one install of a program at most this often (K12 Section 6: an install takes
/// at most 10 minutes).
const INSTALL_EVERY: TimeDelta = TimeDelta::minutes(10);

/// What a start on the hub holds before its transaction.
struct Ready {
    picked: Picked,
    run: Uuid,
    prompt: String,
    workspace: Workspace,
    token: PushToken,
}

/// Starts the oldest waiting trigger of `bot` on the runner of the hub when the runner can take
/// it; asks for the install of its program when the runner lacks it. Returns whether a run started.
///
/// # Errors
/// `Database`, `Unreadable`, `Audit`, `NoHubSignIn` or `Sealing`.
pub(super) async fn start(starter: &Starter, bot: &Bot, now: DateTime<Utc>) -> Result<bool, Error> {
    let running = &starter.running;
    match choice::hub_lacks(bot, &running.link.view()) {
        Some(Lack::Runner) => return Ok(false),
        Some(Lack::Program) => {
            starter.ask_install(bot.definition.program, now);
            return Ok(false);
        }
        None => {}
    }
    let Some(ready) = prepare(running, bot).await? else {
        return Ok(false);
    };
    commit(starter, bot, ready, now).await
}

impl Starter {
    /// Asks the runner to install `program`, at most once in [`INSTALL_EVERY`].
    pub(super) fn ask_install(&self, program: Program, now: DateTime<Utc>) {
        ask_install(&self.running.link, &self.installs, program, now);
    }
}

/// Asks `link` to install `program`, at most once in [`INSTALL_EVERY`] for the runs of the bots
/// and the sessions on the hub together (`installs` is shared).
pub(super) fn ask_install(link: &Link, installs: &Installs, program: Program, now: DateTime<Utc>) {
    let program = on_channel(program);
    let mut installs = installs.lock().unwrap_or_else(PoisonError::into_inner);
    if installs
        .get(&program)
        .is_some_and(|asked| now - *asked < INSTALL_EVERY)
    {
        return;
    }
    if link.install(Uuid::now_v7(), program).is_ok() {
        installs.insert(program, now);
    }
}

/// The trigger, the prompt, the workspace and the token of a run of `bot`; `None` when nothing
/// can start now.
async fn prepare(running: &Running, bot: &Bot) -> Result<Option<Ready>, Error> {
    let Some(picked) = given::pick(running, bot).await? else {
        return Ok(None);
    };
    // A bot on any computer whose oldest trigger changed since the pick of the machine (WKS-049).
    if picked.lead.is_some() {
        return Ok(None);
    }
    let run = Uuid::now_v7();
    let Some(random) = (running.random)() else {
        return Ok(None);
    };
    let mark = Mark::new(random);
    let fits = |prompt: &str| prompt.len() <= HUB_PROMPT_MOST;
    let Some(prompt) = given::prompt(bot, &picked, &mark, fits) else {
        return Ok(None);
    };
    let base = picked.repository.default_branch.clone();
    let repository = compose::clone_address(&picked.repository.name);
    let branch = format!("bot/{}/{run}", bot.definition.name);
    let (Some(repository), Some(base)) = (repository, base.filter(|b| compose::plain_branch(b)))
    else {
        return Ok(None);
    };
    let Ok(token) = running.forge.push_token(bot.definition.repository).await else {
        return Ok(None);
    };
    let workspace = Workspace {
        saved: None,
        repository,
        base,
        branch,
    };
    Ok(Some(Ready {
        picked,
        run,
        prompt,
        workspace,
        token,
    }))
}

/// The frame `start` of `ready`, with the sign-in that the hub opened for it.
fn frame(
    bot: &Bot,
    ready: &Ready,
    sign_in: anima_runner_channel::message::from_hub::SignInCopy,
) -> Option<Start> {
    let token = std::str::from_utf8(ready.token.value.expose()).ok()?;
    Some(Start {
        run: ready.run,
        program: on_channel(bot.definition.program),
        kind: RunKind::BotRun,
        parent: None,
        access: Code::new("full")?,
        prompt: Prompt::new(Zeroizing::new(ready.prompt.clone()))?,
        workspace: Some(Workspace {
            saved: None,
            repository: ready.workspace.repository.clone(),
            base: ready.workspace.base.clone(),
            branch: ready.workspace.branch.clone(),
        }),
        git: Some(Git {
            token: GitToken::new(Zeroizing::new(token.to_owned()))?,
            expires_at: ready.token.expires_at,
        }),
        sign_in,
        limits: RunLimits {
            seconds: RUN_SECONDS,
        },
    })
}

/// Starts `ready` in one transaction with the bot locked (see the module).
async fn commit(
    starter: &Starter,
    listed: &Bot,
    ready: Ready,
    now: DateTime<Utc>,
) -> Result<bool, Error> {
    let running = &starter.running;
    let mut tx = running.pool.begin().await?;
    let bot = match store::get(&mut tx, listed.id, true).await? {
        Some(bot) if choice::may_start(&bot) && bot.definition.place == listed.definition.place => {
            bot
        }
        _ => return give_back(running, ready).await,
    };
    let account = (bot.definition.program, bot.definition.account);
    let (sign_in, held) =
        runner::held_sign_in(&mut *tx, &running.vault, account, Purpose::Run).await?;
    let (run, trigger) = (ready.run, ready.picked.trigger.id);
    let claim = Claim {
        bot: bot.id,
        run,
        trigger,
        device: None,
    };
    if !active_run::claim(&mut tx, claim, now).await?
        || !stored::started(&mut tx, trigger, Some(run)).await?
    {
        return give_back(running, ready).await;
    }
    audit(running, &mut tx, trail::ran(&bot, run, trigger), now).await?;
    let Some(start) = frame(&bot, &ready, sign_in) else {
        return give_back(running, ready).await;
    };
    starter
        .followed
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .insert(run);
    let Ok(reports) = running.link.start(start) else {
        starter
            .followed
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .remove(&run);
        return give_back(running, ready).await;
    };
    if let Err(error) = tx.commit().await {
        let _ = running.link.stop(run, StopReason::Expired);
        starter
            .followed
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .remove(&run);
        running.forge.revoke(ready.token).await;
        return Err(error.into());
    }
    let followed = Followed {
        run,
        bot: bot.id,
        trigger,
        held,
        repository: bot.definition.repository,
        token: ready.token,
    };
    let (shared, set) = (Arc::clone(running), Arc::clone(&starter.followed));
    tokio::spawn(follow::follow(shared, set, followed, reports));
    Ok(true)
}

/// Ends the token of a start that did not happen; the trigger waits.
async fn give_back(running: &Running, ready: Ready) -> Result<bool, Error> {
    running.forge.revoke(ready.token).await;
    Ok(false)
}
