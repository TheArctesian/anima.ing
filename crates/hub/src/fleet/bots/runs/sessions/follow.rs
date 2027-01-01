//! The life of one session on the hub after its start (K12 Sections 5.2, 5.4, 7.3, 7.4 and 7.6).
//!
//! The task reads the reports of the run until it ends: its state and its end go into the receipt
//! of its launch, its events into its thread (as for the run of a bot), each turn that completed and a
//! refusal of the vendor into the state of its account (THR-345), its offer into the memory
//! of the hub, and each `commandResult` into the receipt of its command. It renews the git token
//! as for the run of a bot. At the end it forgets the offer and the commands of the run and ends
//! the token.

use std::sync::Arc;

use anima_runner_channel::message::{
    Code, RunState,
    from_runner::{CommandResult, Events},
};
use tokio::{sync::mpsc, time::Instant};
use uuid::Uuid;

use super::super::super::{
    Error,
    accounts::{self, Held, Shown},
    runner::channel::RunReport,
};
use super::super::{Running, choice, follow as run_follow, forge::PushToken};
use super::Live;
use crate::{
    fleet::agent_threads::remote::hub::{self, RunStep},
    ids::RepositoryId,
};

/// One session that the hub follows.
pub(super) struct Session {
    pub run: Uuid,
    pub held: Held,
    pub repository: RepositoryId,
    pub token: PushToken,
}

/// Follows `session` until its run ends, then records the end.
pub(super) async fn follow(
    running: Arc<Running>,
    live: Arc<Live>,
    mut session: Session,
    mut reports: mpsc::Receiver<RunReport>,
) {
    let (end, shown) = watch(&running, &live, &mut session, &mut reports).await;
    write(&running, &session, end, shown).await;
    live.ended(session.run);
    running.forge.revoke(session.token).await;
}

/// Reads the reports of the run and renews its token until it ends; gives the last step.
async fn watch(
    running: &Running,
    live: &Live,
    session: &mut Session,
    reports: &mut mpsc::Receiver<RunReport>,
) -> (RunStep, Option<Shown>) {
    let expires = session.token.expires_at;
    let mut renew_at = Instant::now() + choice::renew_in(expires, running.clock.now());
    loop {
        tokio::select! {
            report = reports.recv() => {
                let refused = matches!(&report, Some(RunReport::Ended(ended))
                    if ended.result.cause.as_ref().is_some_and(|c| c.as_str() == "sign_in_refused"));
                if let Some(end) = step(running, live, session, report).await {
                    return (end, refused.then_some(Shown::Refused));
                }
            }
            () = tokio::time::sleep_until(renew_at) => {
                let repository = (session.run, session.repository);
                renew_at = run_follow::renew_token(running, repository, &mut session.token).await;
            }
        }
    }
}

/// What one report does; `Some` is the end of the run.
async fn step(
    running: &Running,
    live: &Live,
    session: &Session,
    report: Option<RunReport>,
) -> Option<RunStep> {
    let run = session.run;
    let Some(report) = report else {
        return Some(RunStep::Ended("failed"));
    };
    match report {
        RunReport::Lost => Some(RunStep::Ended("failed")),
        RunReport::Ended(ended) => Some(match ended.result.outcome.as_str() {
            "refused" => RunStep::Refused,
            "stopped" => RunStep::Ended("stopped"),
            "succeeded" => RunStep::Ended("succeeded"),
            _ => RunStep::Ended("failed"),
        }),
        RunReport::State(state) => match state.state {
            RunState::Refused => Some(RunStep::Refused),
            RunState::Running => {
                write(running, session, RunStep::Running, None).await;
                None
            }
            _ => None,
        },
        RunReport::Events(events) => {
            let worked = completed(&events).then_some(Shown::Worked);
            run_follow::keep(running, run, events).await;
            write(running, session, RunStep::Bound, worked).await;
            None
        }
        RunReport::Offer(offer) => {
            live.offered(run, offer.offer, running.clock.now());
            None
        }
        RunReport::CommandResult(result) => {
            answered(running, live, &result).await;
            None
        }
    }
}

/// Records the `commandResult` of a command that the hub gave to the run; a result of a frame
/// that the hub does not wait for (a git token, or a command of an earlier hub) changes nothing.
async fn answered(running: &Running, live: &Live, result: &CommandResult) {
    let Some((account, command)) = live.answered(result.id) else {
        return;
    };
    let recorded = result.outcome.as_str() == "recorded";
    let cause = result.cause.as_ref().map(Code::as_str);
    let written = match running.pool.acquire().await {
        Ok(mut conn) => {
            hub::command_result(&mut conn, (account, &command), (recorded, cause)).await
        }
        Err(error) => Err(error),
    };
    if let Err(error) = written {
        tracing::warn!(job = "hub_sessions", %error, "the result of a command was not recorded");
    }
}

/// Whether a turn completed in `events`.
fn completed(events: &Events) -> bool {
    events.entries.iter().any(|entry| {
        let event = &entry["content"]["event"];
        event["kind"] == "turn_ended" && event["outcome"] == "completed"
    })
}

/// Writes `step` of the run into the receipt of its launch, and what it showed of its account, in one
/// transaction.
async fn write(running: &Running, session: &Session, step: RunStep, shown: Option<Shown>) {
    if let Err(error) = record(running, session, (step, shown)).await {
        tracing::warn!(job = "hub_sessions", %error, "the state of a session was not recorded");
    }
}

async fn record(
    running: &Running,
    session: &Session,
    (step, shown): (RunStep, Option<Shown>),
) -> Result<(), Error> {
    let now = running.clock.now();
    let mut tx = running.pool.begin().await?;
    hub::record_step(&mut tx, session.run, step).await?;
    if let Some(shown) = shown
        && let Some(refused) = accounts::mark(&mut tx, (session.held, shown), now).await?
    {
        super::super::audit(running, &mut tx, refused, now).await?;
    }
    tx.commit().await?;
    Ok(())
}
