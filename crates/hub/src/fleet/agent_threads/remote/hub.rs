//! A start of a session on the hub (TH210; Section 6.16.1 of agent-threads.md, OD-THR151 A,
//! R-780): the launch and its first command in the tables of K10 Section 6.5, with the
//! placement `hub` and no device, so `agentThreadLaunch` and `agentThreadCommand` read the same
//! receipts, with the same retry and `LAUNCH_CONFLICT` rules as a start on a node. The run of the
//! runner of the hub is the holder: its ID is the runner UUID of the launch and the ID of its
//! thread (R-778). No K10 item is made.
//!
//! The hub never stores the prompt: it goes only into the frame `start` of the run (K12 Section
//! 5.4), so the first command is `delivered` with no payload from its admission on. The caller (the
//! bots domain, which holds the runner) checks the gates and sends the frame; this module only
//! writes and reads the rows.

mod commands;
mod place;
mod this_computer;

use chrono::{DateTime, Utc};
use serde::Serialize;
use serde_json::json;
use sqlx::PgConnection;
use subtle::ConstantTimeEq as _;
use uuid::Uuid;

pub(in crate::fleet) use self::commands::{
    Commanded, admit_command, command_result, hub_thread_open, undelivered,
};
pub(crate) use self::place::HubPlace;
pub(in crate::fleet) use self::place::{HubCommand, HubRefusal, HubRequest, OnHub};
pub(in crate::fleet) use self::this_computer::{HubServed, NO_NODE, hub_served, offered_folder};
use super::{
    Actor, Error, LaunchReceipt, MutationPace, Program,
    admission::KEY,
    audit,
    pace::{Caller, Lane},
    store,
};
pub(in crate::fleet) use super::{commands::CommandReceipt, control::Offer};
use crate::{fleet::events::AuditAction, ids::ProjectId};

/// One start on the hub. The prompt is in the retry identity (K10 Section 6.5 B) and nowhere
/// else that the hub keeps.
#[derive(Serialize)]
pub(in crate::fleet) struct HubStart {
    pub launch: Uuid,
    pub project: Uuid,
    pub program: Program,
    pub access: String,
    pub prompt: String,
    /// No person is present: an API key or a declared AI agent.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub unattended: bool,
    /// The account of the hub that the run uses; `None` for the default of the program (THR-342).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub agent_account: Option<Uuid>,
    /// Part of retry identity: two repositories can belong to the same project.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub saved_repository: Option<String>,
}

impl HubStart {
    fn valid(&self) -> bool {
        !self.launch.is_nil()
            && !self.project.is_nil()
            && (self.saved_repository.is_none() || (!self.unattended && self.access == "ask"))
            && matches!(
                self.access.as_str(),
                "full_access" | "accept_edits" | "ask" | "plan"
            )
            && (self.access != "plan" || self.program != Program::Codex)
            && super::valid_prompt(&self.prompt)
    }
}

/// What the run of a launch on the hub said, for its receipt.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::fleet) enum RunStep {
    /// The program runs: the launch is `started`, and its first prompt is recorded.
    Running,
    /// The thread of the run has its first entries: the launch is `bound`.
    Bound,
    /// The runner refused the start (`slots_full`, `egress_open`, `too_small`).
    Refused,
    /// The run ended with the outcome of K10 Section 7 (`succeeded`, `failed`, `stopped`).
    Ended(&'static str),
}

async fn fingerprint(
    conn: &mut PgConnection,
    key: i16,
    start: &HubStart,
) -> Result<Vec<u8>, Error> {
    store::fingerprint(conn, key, "hub-launch", start).await
}

/// The receipt of an earlier start with this `launch`, after the lock of its ID: `None` when the
/// ID is new; `LAUNCH_CONFLICT` when it named different input or a start on a node.
///
/// # Errors
/// `LAUNCH_CONFLICT`, `MALFORMED` or `Database`.
pub(in crate::fleet) async fn prior_start(
    conn: &mut PgConnection,
    account: Uuid,
    start: &HubStart,
) -> Result<Option<LaunchReceipt>, Error> {
    if !start.valid() {
        return Err(Error::malformed());
    }
    store::lock_id(conn, account, &start.launch.to_string()).await?;
    let prior = match store::launch(conn, account, start.launch).await {
        Ok(prior) => prior,
        Err(Error::Refused("LAUNCH_UNKNOWN")) => return Ok(None),
        Err(error) => return Err(error),
    };
    if prior.device_id.is_some() {
        return Err(Error::Refused("LAUNCH_CONFLICT"));
    }
    let digest = fingerprint(conn, prior.key_version, start).await?;
    if !bool::from(prior.fingerprint.as_slice().ct_eq(digest.as_slice())) {
        return Err(Error::Refused("LAUNCH_CONFLICT"));
    }
    let at = store::now(conn).await?;
    Ok(Some(prior.receipt(at)))
}

/// Spends the token of a fresh start before its gates are checked, as for a start on a node (K10
/// Section 6.5 D, R-468): a refused start still spends it.
///
/// # Errors
/// `RATE_LIMITED`.
pub(in crate::fleet) fn spend(
    pace: &MutationPace,
    account: Uuid,
    start: &HubStart,
) -> Result<(), Error> {
    let caller = if start.unattended {
        Caller::Unattended
    } else {
        Caller::Person
    };
    pace.admit(account, (caller, Lane::Prompt))
}

/// Writes a new start on the hub with its run `run`, after [`prior_start`] found none, [`spend`]
/// passed and the caller checked the gates: the launch, its first command and the audit entry
/// (`unattended` and the place `hub`; never the prompt). The caller commits only when the frame
/// `start` went to the runner.
///
/// # Errors
/// `COMMANDS_FULL`, `Audit` or `Database`.
pub(in crate::fleet) async fn admit_start(
    conn: &mut PgConnection,
    (account, start, run): (Uuid, &HubStart, Uuid),
    actor: Actor,
) -> Result<LaunchReceipt, Error> {
    let at = store::now(conn).await?;
    let first = insert(conn, (account, start, run), at).await?;
    let mut change = json!({ "launch": start.launch, "action": "launch", "outcome": "queued" });
    if start.unattended {
        change["unattended"] = json!(true);
    }
    let target = (account, ProjectId::from(start.project), at);
    audit::write_on_hub(conn, target, actor.clone(), (AuditAction::Start, change)).await?;
    let first = json!({ "launch": start.launch, "command": first, "action": "prompt", "outcome": "delivered" });
    audit::write_on_hub(conn, target, actor, (AuditAction::Create, first)).await?;
    Ok(store::launch(conn, account, start.launch)
        .await?
        .receipt(at))
}

async fn insert(
    conn: &mut PgConnection,
    (account, start, run): (Uuid, &HubStart, Uuid),
    at: DateTime<Utc>,
) -> Result<Uuid, Error> {
    let digest = fingerprint(conn, KEY, start).await?;
    let first = Uuid::now_v7();
    let bytes: i32 = sqlx::query_scalar(
        "INSERT INTO agent_threads.launches (account_id, launch_id, work_id, device_id, placement,
            first_command, fingerprint, key_version, project, folder, program, access, admitted_at,
            deadline, claimed_at, lease_end, runner_id, unattended)
         VALUES ($1,$2,$3,NULL,'hub',$4,$5,$6,$7,'',$8,$9,$10,$11,$10,$11,$12,$13)
         RETURNING pg_column_size(ROW(account_id, launch_id, work_id, device_id, first_command,
                                      fingerprint, key_version, deadline))",
    )
    .bind(account)
    .bind(start.launch)
    .bind(Uuid::now_v7())
    .bind(first)
    .bind(digest)
    .bind(KEY)
    .bind(start.project.to_string())
    .bind(start.program.word())
    .bind(&start.access)
    .bind(at)
    .bind(at + store::TEN_MINUTES)
    .bind(run)
    .bind(start.unattended)
    .fetch_one(&mut *conn)
    .await?;
    store::reserve_record(conn, KEY, bytes).await?;
    let first_digest = store::fingerprint(conn, KEY, "first-prompt", &(start.launch, run)).await?;
    commands::insert(
        conn,
        (account, start.launch, &first.to_string(), "prompt"),
        first_digest,
        at,
    )
    .await?;
    Ok(first)
}

/// The receipt of the launch `id` on the hub (`agentThreadLaunch`).
///
/// # Errors
/// `LAUNCH_UNKNOWN` or `Database`.
pub(in crate::fleet) async fn receipt(
    conn: &mut PgConnection,
    account: Uuid,
    id: Uuid,
) -> Result<LaunchReceipt, Error> {
    let at = store::now(conn).await?;
    Ok(store::launch(conn, account, id).await?.receipt(at))
}

/// Records what the run `run` said in the receipt of its launch (K12 Sections 5.2 and 7.6).
/// A step of a run that is no launch on the hub (the run of a bot) changes nothing.
///
/// # Errors
/// `Database`.
pub(in crate::fleet) async fn record_step(
    conn: &mut PgConnection,
    run: Uuid,
    step: RunStep,
) -> Result<(), sqlx::Error> {
    let (launch_sql, first_state, first_cause) = match step {
        RunStep::Running => (
            "evidence = coalesce(evidence, 'created'), publication = coalesce(publication, 'timely'),
             attempt_phase = 'running', lease_end = NULL",
            Some("recorded"),
            None,
        ),
        RunStep::Bound => ("thread_id = runner_id", None, None),
        RunStep::Refused => (
            "evidence = coalesce(evidence, 'refused'), admission_cause = 'target_unavailable',
             attempt_phase = 'refused', lease_end = NULL",
            Some("refused"),
            Some("target_unavailable"),
        ),
        RunStep::Ended(outcome) => {
            ended(conn, run, outcome).await?;
            return Ok(());
        }
    };
    let filter = if step == RunStep::Bound {
        " AND evidence = 'created' AND thread_id IS NULL"
    } else {
        ""
    };
    sqlx::query(&format!(
        "UPDATE agent_threads.launches SET {launch_sql}
         WHERE placement = 'hub' AND runner_id = $1{filter}"
    ))
    .bind(run)
    .execute(&mut *conn)
    .await?;
    if let Some(state) = first_state {
        commands::close_first(conn, run, (state, first_cause)).await?;
    }
    Ok(())
}

/// The end of the run: a launch that never ran gets the evidence of its end; one that ran has its
/// control closed; each command that waits for its result is refused with `thread_ended`.
async fn ended(conn: &mut PgConnection, run: Uuid, outcome: &str) -> Result<(), sqlx::Error> {
    let evidence = match outcome {
        "stopped" => "stopped",
        "expired" => "expired",
        _ => "failed",
    };
    sqlx::query(
        "UPDATE agent_threads.launches SET
             control_closed = coalesce(evidence = 'created', false),
             evidence = coalesce(evidence, $2),
             attempt_phase = CASE WHEN evidence IS NULL THEN $2
                                  WHEN evidence = 'created' THEN 'done' ELSE attempt_phase END,
             lease_end = NULL
         WHERE placement = 'hub' AND runner_id = $1",
    )
    .bind(run)
    .bind(evidence)
    .execute(&mut *conn)
    .await?;
    commands::close_first(conn, run, ("refused", Some("thread_ended"))).await?;
    commands::end_open(conn, run).await
}

/// Ends each launch on the hub that is still open, at the start of the hub: the runner stops each
/// run that the hub does not know (K12 Section 4.4), and this hub follows none yet.
///
/// # Errors
/// `Database`.
pub(in crate::fleet) async fn end_orphans(conn: &mut PgConnection) -> Result<u64, sqlx::Error> {
    let runs: Vec<Uuid> = sqlx::query_scalar(
        "SELECT runner_id FROM agent_threads.launches
         WHERE placement = 'hub' AND NOT control_closed AND NOT retired
           AND (evidence IS NULL OR evidence = 'created')",
    )
    .fetch_all(&mut *conn)
    .await?;
    for run in &runs {
        ended(conn, *run, "expired").await?;
    }
    Ok(u64::try_from(runs.len()).unwrap_or(u64::MAX))
}
