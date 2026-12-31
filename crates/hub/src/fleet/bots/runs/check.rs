//! The test of an account (THR-347, task TH256): one short run on the runner of the hub with a fixed
//! prompt and no project, which shows if the vendor takes the account. Only a caller of K1 starts one;
//! the hub never does, because it uses the account. It makes no thread and no record of a run, and no
//! word of the program comes back.
//!
//! An account that the vendor refused can be tested again: when it works, its bots go on.

use std::{sync::Arc, time::Duration};

use anima_runner_channel::{
    message::{
        Code, RunKind, RunState, StopReason,
        from_hub::{RunLimits, SignInCopy, Start},
    },
    secret::Prompt,
};
use chrono::TimeDelta;
use sqlx::PgPool;
use tokio::sync::mpsc;
use uuid::Uuid;
use zeroize::Zeroizing;

use super::{
    super::{
        Error,
        accounts::{self, Change, Held, Shown, Used, entry},
        model::Program,
        runner::{
            self,
            channel::{Checking, Link, RunReport},
            on_channel,
        },
        store::{accounts as store, sign_ins::Purpose},
        trail::HUB_CLIENT,
    },
    choice::{self, Lack},
    ending::{self, Facts},
};
use crate::{
    clock::Clock,
    fleet::{
        credentials::Vault,
        events::{Bus, Operator, Trail},
    },
    ids::AgentAccountId,
};

/// What a test asks the program.
const PROMPT: &str = "Reply with OK.";
/// The longest test (K12 Section 5.4).
const SECONDS: u32 = 90;
/// The hub follows a test for this long: the test, its start and its clean-up.
const FOLLOWED: Duration = Duration::from_secs(300);
/// Two tests of one account start at least this far apart.
const EVERY: TimeDelta = TimeDelta::minutes(1);

/// What a test needs of the hub.
pub struct Check {
    pub pool: PgPool,
    pub bus: Bus,
    pub vault: Vault,
    pub link: Link,
    pub clock: Arc<dyn Clock>,
}

/// Starts a test of the account `id` and gives the account; the result is in its state when the test
/// ended.
///
/// # Errors
/// `NoAccount`; `NoRunner` or `Installing` when the runner cannot take it; `Checking` while a test runs
/// or within one minute of the last; `NoHubSignIn` when the hub holds no value of it; `Sealing`,
/// `Audit`, `Unreadable` or `Database`.
pub async fn start(check: Check, id: AgentAccountId, trail: Trail<'_>) -> Result<Used, Error> {
    let mut tx = check.pool.begin().await?;
    let account = accounts::used(&mut tx, id).await?.account;
    lacks(&check.link, account.program)?;
    let checking = check.link.check(id).ok_or(Error::Checking)?;
    let now = trail.now;
    if !store::tested(&mut tx, id, (now, now - EVERY)).await? {
        return Err(Error::Checking);
    }
    let named = (account.program, Some(id));
    let (sign_in, held) =
        runner::held_sign_in(&mut *tx, &check.vault, named, Purpose::Check).await?;
    let used = accounts::used(&mut tx, id).await?;
    let started = entry(
        Change::Tested,
        (id, account.program),
        (account.kind, account.device),
        Some(sign_in.copy),
    );
    trail.write(&mut tx, started).await.map_err(Error::Audit)?;
    let run = Uuid::now_v7();
    let frame = frame(run, account.program, sign_in).ok_or(Error::Unreadable)?;
    let reports = check.link.start(frame).map_err(|_| Error::NoRunner)?;
    if let Err(error) = tx.commit().await {
        let _ = check.link.stop(run, StopReason::Expired);
        return Err(error.into());
    }
    tokio::spawn(follow(check, (run, held), reports, checking));
    Ok(used)
}

/// Refuses a runner that cannot take the test; one that lacks the program gets the request to install
/// it, as for the run of a bot.
fn lacks(link: &Link, program: Program) -> Result<(), Error> {
    match choice::runner_lacks(program, &link.view()) {
        None => Ok(()),
        Some(Lack::Runner) => Err(Error::NoRunner),
        Some(Lack::Program) => {
            link.install(Uuid::now_v7(), on_channel(program))
                .map_err(|_| Error::NoRunner)?;
            Err(Error::Installing)
        }
    }
}

fn frame(run: Uuid, program: Program, sign_in: SignInCopy) -> Option<Start> {
    Some(Start {
        run,
        program: on_channel(program),
        kind: RunKind::Check,
        parent: None,
        access: Code::new("ask")?,
        prompt: Prompt::new(Zeroizing::new(PROMPT.to_owned()))?,
        workspace: None,
        git: None,
        sign_in,
        limits: RunLimits { seconds: SECONDS },
    })
}

/// Waits for the end of the test and writes what it showed; then the account can be tested again.
async fn follow(
    check: Check,
    (run, held): (Uuid, Held),
    mut reports: mpsc::Receiver<RunReport>,
    _checking: Checking,
) {
    let Ok(shown) = tokio::time::timeout(FOLLOWED, shown(&mut reports)).await else {
        let _ = check.link.stop(run, StopReason::Expired);
        return;
    };
    let Some(shown) = shown else { return };
    if let Err(error) = record(&check, (held, shown)).await {
        tracing::warn!(job = "account_check", %error, "the result of a test was not recorded");
    }
}

/// What the end of the test shows; `None` for an end that says nothing of the account.
async fn shown(reports: &mut mpsc::Receiver<RunReport>) -> Option<Shown> {
    loop {
        match reports.recv().await? {
            RunReport::Ended(ended) => {
                return Shown::by(ending::reason(Facts::RunnerEnded {
                    outcome: ended.result.outcome.as_str(),
                    cause: ended.result.cause.as_ref().map(Code::as_str),
                }));
            }
            RunReport::Lost => return None,
            RunReport::State(state) if state.state == RunState::Refused => return None,
            _ => {}
        }
    }
}

async fn record(check: &Check, result: (Held, Shown)) -> Result<(), Error> {
    let now = check.clock.now();
    let mut tx = check.pool.begin().await?;
    if let Some(refused) = accounts::mark(&mut tx, result, now).await? {
        Trail::new(&check.bus, (Operator::hub(), HUB_CLIENT), now)
            .write(&mut tx, refused)
            .await
            .map_err(Error::Audit)?;
    }
    tx.commit().await?;
    Ok(())
}
