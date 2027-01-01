//! Bots of Code: standing agents that the hub keeps (THR-261 to THR-285; task TH189 of
//! docs/proposals/agent-threads.md; K1 approved by R-768).
//!
//! This domain keeps the record of a bot and serves its K1 roots: make, change, pause, resume,
//! stop, delete, "Who may ask", the confirmation of the terms and the reads. It reads the
//! events of GitHub that start a run ([`events`], TH191) and the times of the schedule
//! ([`schedule`], TH190), and keeps them waiting until [`runs`] starts them (TH193). The accounts
//! of agent programs on the hub are [`accounts`] (TH255), their sign-ins are [`sign_ins`], and the runner of the hub that reads them is
//! [`runner`] (TH204). The import of the bots of other apps and the Anima bot file are
//! [`import`] (TH222). Each change writes its audit entry in its own
//! transaction ([`trail`]). No error, no entry and no log holds the instructions (THR-280).

pub mod accounts;
pub mod askers;
pub mod definition;
pub mod events;
pub mod graphql;
pub mod import;
pub mod model;
pub mod pauses;
pub mod runner;
pub mod runs;
pub mod schedule;
pub mod sign_ins;
mod store;
#[cfg(test)]
mod tests;
pub mod trail;

use chrono::{DateTime, Utc};
use sqlx::{PgConnection, PgPool};
use uuid::Uuid;

use self::definition::Refusal;
use self::model::{Bot, Definition, Place, Run, RunResult, Terms, Trigger, TriggerOutcome};
use crate::{
    engine::extensions::{self, CODE},
    fleet::{
        agent_threads::remote::{self, Pair},
        credentials, devices,
    },
    ids::{BotId, DeviceId},
    work::projects,
};

/// Why a bot operation failed. Fixed words: never a value of the input, so never the
/// instructions (THR-280, LOG-007).
#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("no bot has this ID")]
    NotFound,
    #[error("no project has this ID")]
    NoProject,
    #[error("no repository has this ID")]
    NoRepository,
    #[error("no device has this ID")]
    NoDevice,
    #[error("the definition of the bot is not valid")]
    Invalid(Vec<Refusal>),
    #[error("a different bot has this name")]
    NameTaken,
    #[error("the bot changed since this revision")]
    Stale,
    #[error("a run of the bot is active")]
    RunActive,
    #[error("the runner of the hub cannot take the stop now")]
    RunnerBusy,
    #[error("a run on a node stops from its thread")]
    NodeRun,
    #[error("this request started a run of a different bot")]
    RequestTaken,
    #[error("a stored bot cannot be read")]
    Unreadable,
    #[error("device store error")]
    Devices(#[source] devices::Error),
    #[error("the audit entry could not be written")]
    Audit(#[source] crate::fleet::events::Error),
    #[error("no account of an agent program has this ID")]
    NoAccount,
    #[error("the hub holds no copy of the sign-in of the program")]
    NoHubSignIn,
    #[error("the runner of the hub cannot take a run now")]
    NoRunner,
    #[error("the runner does not have the program yet")]
    Installing,
    #[error("a test of the account runs, or the last one is less than a minute old")]
    Checking,
    /// The source names the fault of the key or of the value, never a byte of the sign-in.
    #[error("the copy of the sign-in cannot be sealed or opened")]
    Sealing(#[source] credentials::Error),
    #[error("a notification could not be queued")]
    Notice(#[source] crate::fleet::notifications::Error),
    /// Code is off, or its switch could not be read.
    #[error("the switch of Code: {0}")]
    Switch(#[from] extensions::Error),
    #[error("database error")]
    Database(#[from] sqlx::Error),
}

/// Whether Code is on. While it is off the hub reads no schedule and no event of a bot, and starts no
/// run (EXT-022).
async fn code_is_on(db: &PgPool) -> Result<bool, Error> {
    Ok(extensions::on_keys(db).await?.contains(&CODE))
}

impl Error {
    fn invalid(field: &'static str, message: &'static str) -> Self {
        Self::Invalid(vec![Refusal { field, message }])
    }
}

/// Each bot, by name.
///
/// # Errors
/// `Database` or `Unreadable`.
pub async fn list(db: &PgPool) -> Result<Vec<Bot>, Error> {
    store::list(db).await
}

/// One bot; `None` when no bot has this ID.
///
/// # Errors
/// `Database` or `Unreadable`.
pub async fn get(db: &PgPool, id: BotId) -> Result<Option<Bot>, Error> {
    store::get(&mut *db.acquire().await?, id, false).await
}

/// Whether the bot is paused, or is gone.
///
/// # Errors
/// `Database` or `Unreadable`.
pub async fn is_paused(conn: &mut PgConnection, id: BotId) -> Result<bool, Error> {
    let bot = store::get(conn, id, false).await?;
    Ok(bot.is_none_or(|bot| bot.paused))
}

/// The bot, locked for the change of this transaction, when its revision is `revision` (any
/// revision when `None`).
async fn locked(conn: &mut PgConnection, id: BotId, revision: Option<i32>) -> Result<Bot, Error> {
    let bot = store::get(conn, id, true).await?.ok_or(Error::NotFound)?;
    match revision {
        Some(revision) if revision != bot.revision => Err(Error::Stale),
        _ => Ok(bot),
    }
}

/// Reads the bot again after a change of this transaction.
async fn reread(conn: &mut PgConnection, id: BotId) -> Result<Bot, Error> {
    store::get(conn, id, false).await?.ok_or(Error::NotFound)
}

/// Checks what the definition names: the project, a repository of that project, and for a
/// node the device and a folder that it offered for this program and this project (THR-264,
/// OD-THR143). The read of the offer takes an offer that expired too.
///
/// # Errors
/// `NoProject`, `NoRepository`, `NoDevice`, `Invalid` for a repository of a different project
/// or a folder that was never offered.
pub async fn verify(db: &PgPool, definition: &Definition) -> Result<(), Error> {
    if !projects::project_exists(db, definition.project).await? {
        return Err(Error::NoProject);
    }
    match projects::project_of_repository(db, definition.repository).await? {
        None => return Err(Error::NoRepository),
        Some(project) if project != definition.project => {
            return Err(Error::invalid(
                "repositoryId",
                "Choose a repository of the project of the bot.",
            ));
        }
        Some(_) => {}
    }
    let Place::Node { device, folder } = &definition.place else {
        return Ok(());
    };
    devices::get(db, *device)
        .await
        .map_err(|error| match error {
            devices::Error::NotFound(_) => Error::NoDevice,
            other => Error::Devices(other),
        })?;
    if offered(db, *device, folder, definition).await? {
        Ok(())
    } else {
        Err(Error::invalid(
            "place.folder",
            "Choose a folder that the node offered for this program and this project.",
        ))
    }
}

async fn offered(
    db: &PgPool,
    device: DeviceId,
    folder: &str,
    definition: &Definition,
) -> Result<bool, Error> {
    let program = match definition.program {
        model::Program::ClaudeCode => remote::Program::ClaudeCode,
        model::Program::Codex => remote::Program::Codex,
    };
    let pair = Pair {
        project: definition.project.into(),
        folder: folder.to_owned(),
        program,
    };
    Ok(remote::offered(db, device.into(), &pair).await?)
}

/// Makes a bot from a definition that [`verify`] accepted. Its list "Who may ask" starts
/// empty: the hub does not record the account that owns its GitHub App (TH191 reads it).
///
/// # Errors
/// `NameTaken` or `Database`.
pub async fn make(
    conn: &mut PgConnection,
    definition: &Definition,
    now: DateTime<Utc>,
) -> Result<Bot, Error> {
    let id = BotId::from(Uuid::now_v7());
    store::write_definition(conn, (id, true), definition, now).await?;
    reread(conn, id).await
}

/// Replaces the definition of a bot at `revision`. Each change clears the confirmation of the
/// terms (OD-THR142 C); "Who may ask" stays. Returns the bot before and after.
///
/// # Errors
/// `NotFound`, `Stale`, `NameTaken` or `Database`.
pub async fn change(
    conn: &mut PgConnection,
    (id, revision): (BotId, i32),
    definition: &Definition,
    now: DateTime<Utc>,
) -> Result<(Bot, Bot), Error> {
    let before = locked(conn, id, Some(revision)).await?;
    store::write_definition(conn, (id, false), definition, now).await?;
    Ok((before, reread(conn, id).await?))
}

/// Pauses a bot (`true`) or resumes it (`false`). A bot that is paused stays paused. Returns
/// the bot after, and the count of the triggers that came during the pause.
///
/// # Errors
/// `NotFound` or `Database`.
pub async fn set_paused(
    conn: &mut PgConnection,
    id: BotId,
    paused: bool,
    now: DateTime<Utc>,
) -> Result<(Bot, i32), Error> {
    let before = locked(conn, id, None).await?;
    store::set_paused(conn, id, paused, now).await?;
    Ok((reread(conn, id).await?, before.skipped_while_paused))
}

/// Stops the active run of a bot (THR-049, THR-279) and gives the bot and the run that it
/// stopped. A run on the hub gets `stop` with the reason `bot_stopped` (K12 Section 7.5), and its
/// `ended` clears the active run; with no channel to the runner the run is lost, so the active run
/// clears at once and its record ends as stopped (THR-296). With no active run it stops nothing
/// and changes nothing.
///
/// # Errors
/// `NotFound`; `RunnerBusy` when the queue of the channel is full; `NodeRun` for a run on a node,
/// which stops from its thread.
pub async fn stop(
    conn: &mut PgConnection,
    id: BotId,
    link: &runner::channel::Link,
    now: DateTime<Utc>,
) -> Result<(Bot, Option<Uuid>), Error> {
    let bot = locked(conn, id, None).await?;
    let Some(run) = bot.active_run else {
        return Ok((bot, None));
    };
    if bot.active_device.is_some() {
        return Err(Error::NodeRun);
    }
    match link.stop(run, anima_runner_channel::message::StopReason::BotStopped) {
        Ok(()) => Ok((bot, Some(run))),
        Err(runner::channel::Unavailable::NoChannel) => {
            let reason = model::RunReason::StoppedWithoutRunner;
            store::active_run::release(&mut *conn, (id, run), reason, now).await?;
            Ok((reread(conn, id).await?, Some(run)))
        }
        Err(_) => Err(Error::RunnerBusy),
    }
}

/// Deletes the record of a bot. `confirm` must be its name (MCP-007). The threads of its runs
/// stay (THR-279). Returns the bot as it was.
///
/// # Errors
/// `NotFound`, `Invalid` for a confirmation that is not the name, `RunActive` or `Database`.
pub async fn delete(conn: &mut PgConnection, id: BotId, confirm: &str) -> Result<Bot, Error> {
    let bot = locked(conn, id, None).await?;
    if confirm != bot.definition.name {
        return Err(Error::invalid(
            "confirm",
            "Type the name of the bot to delete it.",
        ));
    }
    if bot.active_run.is_some() {
        return Err(Error::RunActive);
    }
    store::delete(conn, id).await?;
    Ok(bot)
}

/// Replaces "Who may ask" at `revision` (THR-268). Returns the bot after, with the accounts
/// added and removed. The caller has checked that a person asks (THR-262).
///
/// # Errors
/// `NotFound`, `Stale` or `Database`.
pub async fn set_askers(
    conn: &mut PgConnection,
    (id, revision): (BotId, i32),
    accounts: &[i64],
    now: DateTime<Utc>,
) -> Result<(Bot, Vec<i64>, Vec<i64>), Error> {
    let before = locked(conn, id, Some(revision)).await?;
    let old: Vec<i64> = before.askers.iter().map(|asker| asker.account).collect();
    let (added, removed) = askers::difference(&old, accounts);
    store::set_askers(conn, id, accounts, now).await?;
    Ok((reread(conn, id).await?, added, removed))
}

/// Whether a confirmation of the terms needs `hubLoad`: a bot that may run on the hub (on the hub,
/// or on any device, THR-291), when the hub is small (THR-290, [`runner::load`]).
#[must_use]
pub const fn hub_load_warning(bot: &Bot, small_hub: bool) -> bool {
    small_hub && bot.definition.place.may_use_hub()
}

/// Confirms the terms of a bot at `revision` (THR-273), by any write token (OD-THR141 B). A bot
/// on a small hub needs `hub_load` (THR-290). Returns the bot after and the confirmation.
///
/// # Errors
/// `NotFound`, `Stale`, `Invalid` when `hubLoad` is needed and not given, or `Database`.
pub async fn confirm_terms(
    conn: &mut PgConnection,
    (id, revision): (BotId, i32),
    (hub_load, small_hub): (bool, bool),
    now: DateTime<Utc>,
) -> Result<(Bot, Terms), Error> {
    let bot = locked(conn, id, Some(revision)).await?;
    if hub_load_warning(&bot, small_hub) && !hub_load {
        return Err(Error::invalid(
            "hubLoad",
            "Confirm that a run uses the processor and the memory of the hub.",
        ));
    }
    let terms = Terms {
        at: now,
        revision,
        program: bot.definition.program,
        place: bot.definition.place.clone(),
    };
    store::set_terms(conn, id, &terms).await?;
    Ok((reread(conn, id).await?, terms))
}

/// One page of the triggers of a bot, newest first.
#[derive(Clone, Debug)]
pub struct TriggerQuery {
    pub bot: BotId,
    pub outcome: Option<TriggerOutcome>,
    /// 1 to 100.
    pub first: u8,
    /// The time and the ID of the last trigger of the page before.
    pub after: Option<(DateTime<Utc>, Uuid)>,
}

/// The triggers of a page, and whether a page follows.
///
/// # Errors
/// `NotFound` for an unknown bot, `Database` or `Unreadable`.
pub async fn triggers(db: &PgPool, query: &TriggerQuery) -> Result<(Vec<Trigger>, bool), Error> {
    if get(db, query.bot).await?.is_none() {
        return Err(Error::NotFound);
    }
    Ok(page(store::triggers(db, query).await?, query.first))
}

/// The bot whose run `run` is open on `device`; `None` when it ended or runs elsewhere. The record
/// stays open until the transaction ends.
///
/// # Errors
/// `Database`.
pub async fn open_run(
    conn: &mut PgConnection,
    run: Uuid,
    device: DeviceId,
) -> Result<Option<BotId>, Error> {
    store::active_run::held_open(conn, run, device).await
}

/// One page of the runs of a bot, newest first (THR-296).
#[derive(Clone, Debug)]
pub struct RunQuery {
    pub bot: BotId,
    pub result: Option<RunResult>,
    /// 1 to 100.
    pub first: u8,
    /// The start and the ID of the last run of the page before.
    pub after: Option<(DateTime<Utc>, Uuid)>,
}

/// The runs of a page with the active one, and whether a page follows.
///
/// # Errors
/// `NotFound` for an unknown bot, `Database` or `Unreadable`.
pub async fn run_page(db: &PgPool, query: &RunQuery) -> Result<(Vec<Run>, bool), Error> {
    if get(db, query.bot).await?.is_none() {
        return Err(Error::NotFound);
    }
    Ok(page(
        store::run_history::runs(db, query).await?,
        query.first,
    ))
}

/// The first `first` of `rows`, and whether more came.
fn page<T>(mut rows: Vec<T>, first: u8) -> (Vec<T>, bool) {
    let more = rows.len() > usize::from(first);
    rows.truncate(usize::from(first));
    (rows, more)
}
