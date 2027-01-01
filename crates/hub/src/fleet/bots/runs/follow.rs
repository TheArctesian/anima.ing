//! The life of one run on the hub after its start (K12 Sections 5.2, 5.4, 7.3 and 7.6).
//!
//! The task reads the reports of the run until it ends. It writes each batch of events as entries
//! of the thread of the run, then acknowledges it, so the runner frees its buffer. It sends a new
//! git token 10 minutes before GitHub ends the one the run holds, and tries again each minute while GitHub cannot give one. At the end it clears the
//! active run of the bot and ends the token; when the runner refused the start (`egress_open`,
//! `too_small`, `slots_full`), the trigger waits again with `RUNNER_NOT_READY`. A run that
//! succeeded then posts its reply ([`reply`]).

use std::{
    collections::HashSet,
    sync::{Arc, Mutex, PoisonError},
};

use anima_runner_channel::{
    message::{
        Code, RunState,
        from_hub::{Command, Git, Payload},
        from_runner::Events,
    },
    secret::GitToken,
};
use tokio::{sync::mpsc, time::Instant};
use uuid::Uuid;
use zeroize::Zeroizing;

use super::super::{
    Error,
    accounts::{self, Held, Shown},
    model::{RunReason, RunResult},
    pauses,
    runner::channel::RunReport,
    store::runs as stored,
};
use super::{
    Running, choice,
    ending::{self, Facts},
    forge::PushToken,
    reply::{self, Ended},
    thread,
};
use crate::ids::{BotId, BotTriggerId, RepositoryId};

/// One run that the hub follows.
pub(super) struct Followed {
    pub run: Uuid,
    pub bot: BotId,
    pub trigger: BotTriggerId,
    pub held: Held,
    pub repository: RepositoryId,
    pub token: PushToken,
}

/// What a report does to the run.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Step {
    Go,
    End(RunReason),
}

/// The step of one report; `None` is the end of the feed. An `events` batch is written and
/// acknowledged here.
async fn step(running: &Running, run: Uuid, report: Option<RunReport>) -> Step {
    match report {
        None | Some(RunReport::Lost) => Step::End(RunReason::RunnerLost),
        Some(RunReport::Ended(ended)) => Step::End(ending::reason(Facts::RunnerEnded {
            outcome: ended.result.outcome.as_str(),
            cause: ended.result.cause.as_ref().map(Code::as_str),
        })),
        Some(RunReport::State(state)) if state.state == RunState::Refused => {
            let cause = state.cause.as_ref().map(Code::as_str);
            Step::End(ending::reason(Facts::RunnerRefused(cause)))
        }
        Some(RunReport::Events(events)) => {
            keep(running, run, events).await;
            Step::Go
        }
        Some(_) => Step::Go,
    }
}

/// Writes one batch of events as entries of the thread of `run`, then acknowledges it. A batch
/// that the database did not take is not acknowledged: the runner keeps it and sends it again.
pub(super) async fn keep(running: &Running, run: Uuid, events: Events) {
    match thread::keep((&running.pool, &running.arrivals), run, events).await {
        Ok(kept) => acknowledge(running, run, kept),
        Err(error) => {
            tracing::warn!(job = "bot_runs", %error, "the events of a run were not stored");
        }
    }
}

/// Frees the buffer of `run` up to `sequence` on the runner.
fn acknowledge(running: &Running, run: Uuid, sequence: u64) {
    if running.link.ack(run, sequence).is_err() {
        tracing::info!(
            job = "bot_runs",
            "the events of a run were not acknowledged"
        );
    }
}

/// Follows `run` until it ends, then settles it, ends its token and, when this task cleared the
/// active run of a run that succeeded, posts its reply (THR-270).
pub(super) async fn follow(
    running: Arc<Running>,
    followed: Arc<Mutex<HashSet<Uuid>>>,
    mut run: Followed,
    mut reports: mpsc::Receiver<RunReport>,
) {
    let end = watch(&running, &mut run, &mut reports).await;
    let released = match settle(&running, &run, end).await {
        Ok(released) => released,
        Err(error) => {
            tracing::warn!(job = "bot_runs", %error, "the end of a run was not recorded");
            false
        }
    };
    followed
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .remove(&run.run);
    let (bot, id) = (run.bot, run.run);
    running.forge.revoke(run.token).await;
    // Only the final message of a run that succeeded is its reply (THR-270).
    if released && end.result() == RunResult::Succeeded {
        let ended = Ended {
            bot,
            run: id,
            thread: id,
            device: None,
        };
        reply::post(&running, ended).await;
    }
}

/// Reads the reports of `run` and renews its token until it ends.
async fn watch(
    running: &Running,
    run: &mut Followed,
    reports: &mut mpsc::Receiver<RunReport>,
) -> RunReason {
    let mut renew_at = Instant::now() + choice::renew_in(run.token.expires_at, running.clock.now());
    loop {
        tokio::select! {
            report = reports.recv() => {
                if let Step::End(end) = step(running, run.run, report).await {
                    return end;
                }
            }
            () = tokio::time::sleep_until(renew_at) => {
                renew_at = renew(running, run).await;
            }
        }
    }
}

/// Sends a new git token to the run (K12 Sections 5.4 and 7.4), and gives the time of the next
/// renewal. The old token ends by itself within 10 minutes: a push that holds it may still be
/// running.
async fn renew(running: &Running, run: &mut Followed) -> Instant {
    renew_token(running, (run.run, run.repository), &mut run.token).await
}

/// Sends a new git token of `repository` to the run `run` and keeps it in `token`, and gives the
/// time of the next renewal (K12 Sections 5.4 and 7.4): for a run of a bot and for a session on the
/// hub (TH210).
pub(super) async fn renew_token(
    running: &Running,
    (run, repository): (Uuid, RepositoryId),
    token: &mut PushToken,
) -> Instant {
    let retry = Instant::now() + choice::RENEW_RETRY;
    let Ok(new) = running.forge.push_token(repository).await else {
        return retry;
    };
    let Some(git) = git_of(&new) else {
        return retry;
    };
    let command = Command {
        run,
        id: Uuid::now_v7(),
        payload: Payload::Git(git),
    };
    if running.link.command(command).is_err() {
        running.forge.revoke(new).await;
        return retry;
    }
    let next = Instant::now() + choice::renew_in(new.expires_at, running.clock.now());
    *token = new;
    next
}

/// The payload of a new token: typed, so the token is only ever in buffers that are wiped.
fn git_of(token: &PushToken) -> Option<Git> {
    let text = std::str::from_utf8(token.value.expose()).ok()?;
    Some(Git {
        token: GitToken::new(Zeroizing::new(text.to_owned()))?,
        expires_at: token.expires_at,
    })
}

/// Clears the active run of the bot and ends its record with `end`; a start that the runner refused
/// gives its trigger back to the wait. Marks the account with what the end shows (THR-345). Returns
/// whether this call cleared it.
async fn settle(running: &Running, run: &Followed, end: RunReason) -> Result<bool, Error> {
    let now = running.clock.now();
    let mut tx = running.pool.begin().await?;
    if end.result() == RunResult::Refused {
        stored::unstarted(&mut tx, run.trigger).await?;
    }
    let refused = match Shown::by(end) {
        Some(shown) => accounts::mark(&mut tx, (run.held, shown), now).await?,
        None => None,
    };
    let ended = ((run.bot, run.run), end);
    let released = pauses::end_run(&mut tx, &running.bus, ended, now).await?;
    if let Some(refused) = refused {
        super::audit(running, &mut tx, refused, now).await?;
    }
    tx.commit().await?;
    Ok(released)
}
