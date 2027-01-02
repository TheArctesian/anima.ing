//! The commands of a thread on the hub (TH210, R-780; K10 Section 6.5 C and D, K12
//! Section 7.4): the same receipts, retry identity and checks of the live offer as a command of a
//! node, in `remote_commands` with the placement `hub`. The runner gets the command at once in a
//! frame `command`, so a command is `delivered` from its admission on and the hub stores no
//! payload; its `commandResult` closes it.

use chrono::{DateTime, Utc};
use serde_json::json;
use sqlx::PgConnection;
use subtle::ConstantTimeEq as _;
use uuid::Uuid;

use super::super::{
    Actor, Error, Launch, MutationPace,
    admission::KEY,
    audit,
    commands::{CommandReceipt, Payload, offered, pick, receipt},
    control::Offer,
    pace::Caller,
    store,
};
use crate::{fleet::events::AuditAction, ids::ProjectId};

/// The causes of a `commandResult` that the hub keeps (K10 Section 6.5 C, K12 Section 7.4); each
/// other cause of a runner is kept as none.
const CAUSES: [&str; 10] = [
    "thread_unknown",
    "thread_ended",
    "request_unknown",
    "request_resolved",
    "request_expired",
    "busy",
    "invalid_answer",
    "target_stale",
    "cancelled_by_stop",
    "no_process",
];

/// The open commands of one launch, and the prompts among them (K10 Section 6.5 C: 32 and 31).
const OPEN_MOST: i64 = 32;
const PROMPTS_MOST: i64 = 31;

/// What an admission of a command of a thread on the hub gives.
pub(in crate::fleet) enum Commanded {
    /// The same command came before: its receipt, and nothing goes to the runner.
    Prior(CommandReceipt),
    /// A new command: its receipt, and the payload that goes to the run `run`. A stop by kind is
    /// now the stop of the target that the live offer named (R-773).
    New {
        receipt: CommandReceipt,
        payload: Payload,
        run: Uuid,
    },
}

/// The launch on the hub whose thread is `thread`, while its control is open.
async fn hub_launch_of(
    conn: &mut PgConnection,
    account: Uuid,
    thread: Uuid,
) -> Result<Option<Launch>, sqlx::Error> {
    sqlx::query_as(
        "SELECT * FROM agent_threads.launches
         WHERE account_id = $1 AND placement = 'hub' AND thread_id = $2 AND evidence = 'created'
           AND NOT control_closed AND NOT retired",
    )
    .bind(account)
    .bind(thread)
    .fetch_optional(conn)
    .await
}

/// Admits the command `command` of the thread `thread` on the hub, with `offer`, the live offer of
/// its run. The caller sends the payload of [`Commanded::New`] to the runner before it commits.
///
/// # Errors
/// `MALFORMED`, `COMMAND_CONFLICT`, `RATE_LIMITED`, `thread_unknown`, `invalid_answer`,
/// `target_stale`, `COMMANDS_FULL`, `Audit` or `Database`.
pub(in crate::fleet) async fn admit_command(
    conn: &mut PgConnection,
    (account, actor, (pace, caller)): (Uuid, Actor, (&MutationPace, Caller)),
    (command, thread): (&str, Uuid),
    (payload, offer): (Payload, Option<&Offer>),
) -> Result<Commanded, Error> {
    if matches!(payload, Payload::Prompt { files: Some(_), .. }) {
        return Err(Error::malformed());
    }
    if command.is_empty() || command.len() > 256 || command.chars().any(char::is_control) {
        return Err(Error::malformed());
    }
    store::lock_id(conn, account, command).await?;
    if let Some(prior) = prior(conn, account, (command, thread), &payload).await? {
        return Ok(Commanded::Prior(prior));
    }
    pace.admit(account, (caller, payload.lane()))?;
    payload.validate()?;
    let launch = hub_launch_of(conn, account, thread)
        .await?
        .ok_or(Error::Refused("thread_unknown"))?;
    let run = launch.runner_id.ok_or(Error::Refused("thread_unknown"))?;
    let digest = store::fingerprint(conn, KEY, "command", &(thread, &payload)).await?;
    let payload = resolved(payload, offer)?;
    capacity(conn, launch.id, matches!(payload, Payload::Prompt { .. })).await?;
    let at = store::now(conn).await?;
    insert(
        conn,
        (account, launch.id, command, payload.kind()),
        digest,
        at,
    )
    .await?;
    let project = launch
        .project
        .parse::<Uuid>()
        .map_err(|_| Error::malformed())?;
    let change = json!({ "thread": thread, "action": payload.kind(), "outcome": "delivered" });
    let target = (account, ProjectId::from(project), at);
    audit::write_on_hub(conn, target, actor, (AuditAction::Create, change)).await?;
    Ok(Commanded::New {
        receipt: receipt(conn, account, command).await?,
        payload,
        run,
    })
}

async fn prior(
    conn: &mut PgConnection,
    account: Uuid,
    (command, thread): (&str, Uuid),
    payload: &Payload,
) -> Result<Option<CommandReceipt>, Error> {
    let row: Option<(Vec<u8>, i16)> = sqlx::query_as(
        "SELECT fingerprint, key_version FROM agent_threads.remote_commands
         WHERE account_id = $1 AND command_id = $2",
    )
    .bind(account)
    .bind(command)
    .fetch_optional(&mut *conn)
    .await?;
    let Some((fingerprint, key)) = row else {
        return Ok(None);
    };
    let digest = store::fingerprint(conn, key, "command", &(thread, payload)).await?;
    if !bool::from(fingerprint.as_slice().ct_eq(digest.as_slice())) {
        return Err(Error::Refused("COMMAND_CONFLICT"));
    }
    receipt(conn, account, command).await.map(Some)
}

/// The payload checked against the live offer, as for a node (K10 Section 6.5 D): a stop by kind
/// takes the one target of that kind that the offer names, else `target_stale`.
fn resolved(payload: Payload, offer: Option<&Offer>) -> Result<Payload, Error> {
    let refusal = match &payload {
        Payload::Prompt { .. } => "thread_unknown",
        Payload::Answer { .. } => "invalid_answer",
        Payload::Stop { .. } | Payload::StopTree | Payload::StopLive { .. } => "target_stale",
    };
    let offer = offer.ok_or(Error::Refused(refusal))?;
    let payload = match payload {
        Payload::StopLive { stop } => Payload::Stop {
            target: pick(&offer.stop_targets, stop).ok_or(Error::Refused(refusal))?,
        },
        other => other,
    };
    if offered(offer, &payload) {
        Ok(payload)
    } else {
        Err(Error::Refused(refusal))
    }
}

async fn capacity(conn: &mut PgConnection, launch: Uuid, prompt: bool) -> Result<(), Error> {
    let (total, prompts): (i64, i64) = sqlx::query_as(
        "SELECT count(*), count(*) FILTER (WHERE kind = 'prompt') FROM agent_threads.remote_commands
         WHERE placement = 'hub' AND launch_id = $1 AND state IN ('waiting', 'delivered')",
    )
    .bind(launch)
    .fetch_one(conn)
    .await?;
    if total >= OPEN_MOST || (prompt && prompts >= PROMPTS_MOST) {
        return Err(Error::Refused("COMMANDS_FULL"));
    }
    Ok(())
}

/// Writes a command of a launch on the hub as `delivered`, with no payload.
pub(super) async fn insert(
    conn: &mut PgConnection,
    (account, launch, command, kind): (Uuid, Uuid, &str, &str),
    fingerprint: Vec<u8>,
    at: DateTime<Utc>,
) -> Result<(), Error> {
    let bytes: i32 = sqlx::query_scalar(
        "INSERT INTO agent_threads.remote_commands (
             account_id, command_id, device_id, placement, launch_id, kind, payload, fingerprint,
             key_version, state, created_at, deadline, delivered_at
         ) VALUES ($1,$2,NULL,'hub',$3,$4,NULL,$5,$6,'delivered',$7,$8,$7)
          RETURNING pg_column_size(ROW(account_id, command_id, device_id, launch_id,
                                      fingerprint, key_version, kind, deadline))",
    )
    .bind(account)
    .bind(command)
    .bind(launch)
    .bind(kind)
    .bind(fingerprint)
    .bind(KEY)
    .bind(at)
    .bind(at + store::TEN_MINUTES)
    .fetch_one(&mut *conn)
    .await?;
    store::reserve_record(conn, KEY, bytes).await
}

/// Records the `commandResult` of the runner for the command `command` (K12 Section 7.4). The
/// first result of a command wins; a cause that K10 does not name is kept as none.
///
/// # Errors
/// `Database`.
pub(in crate::fleet) async fn command_result(
    conn: &mut PgConnection,
    (account, command): (Uuid, &str),
    (recorded, cause): (bool, Option<&str>),
) -> Result<(), sqlx::Error> {
    let cause = cause.filter(|cause| CAUSES.contains(cause));
    close(
        conn,
        (account, command),
        (if recorded { "recorded" } else { "refused" }, cause),
    )
    .await
}

async fn close(
    conn: &mut PgConnection,
    (account, command): (Uuid, &str),
    (state, cause): (&str, Option<&str>),
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "UPDATE agent_threads.remote_commands
         SET state = $3, cause = $4, payload = NULL, closed_at = clock_timestamp()
         WHERE account_id = $1 AND command_id = $2 AND placement = 'hub' AND state = 'delivered'",
    )
    .bind(account)
    .bind(command)
    .bind(state)
    .bind(cause)
    .execute(conn)
    .await?;
    Ok(())
}

/// Refuses the new command `command` with `busy` when the runner could not take its frame (no
/// channel, or a full queue), and gives its receipt.
///
/// # Errors
/// `Database`.
pub(in crate::fleet) async fn undelivered(
    conn: &mut PgConnection,
    (account, command): (Uuid, &str),
) -> Result<CommandReceipt, Error> {
    close(conn, (account, command), ("refused", Some("busy"))).await?;
    receipt(conn, account, command).await
}

/// Closes the first command of the launch of the run `run`, while it waits for its result.
pub(super) async fn close_first(
    conn: &mut PgConnection,
    run: Uuid,
    (state, cause): (&str, Option<&str>),
) -> Result<(), sqlx::Error> {
    let first: Option<(Uuid, Uuid)> = sqlx::query_as(
        "SELECT account_id, first_command FROM agent_threads.launches
         WHERE placement = 'hub' AND runner_id = $1",
    )
    .bind(run)
    .fetch_optional(&mut *conn)
    .await?;
    let Some((account, first)) = first else {
        return Ok(());
    };
    close(conn, (account, &first.to_string()), (state, cause)).await
}

/// Refuses each command of the launch of the run `run` that waits for its result: the run ended.
pub(super) async fn end_open(conn: &mut PgConnection, run: Uuid) -> Result<(), sqlx::Error> {
    sqlx::query(
        "UPDATE agent_threads.remote_commands command
         SET state = 'refused', cause = 'thread_ended', payload = NULL, closed_at = clock_timestamp()
         FROM agent_threads.launches launch
         WHERE launch.placement = 'hub' AND launch.runner_id = $1
           AND command.account_id = launch.account_id AND command.launch_id = launch.launch_id
           AND command.placement = 'hub' AND command.state = 'delivered'",
    )
    .bind(run)
    .execute(conn)
    .await?;
    Ok(())
}

/// Whether `thread` is a thread on the hub of a launch of `account` whose control is open: its
/// offer can then be read (`agentThreadControl`).
///
/// # Errors
/// `Database`.
pub(in crate::fleet) async fn hub_thread_open(
    conn: &mut PgConnection,
    account: Uuid,
    thread: Uuid,
) -> Result<bool, sqlx::Error> {
    Ok(hub_launch_of(conn, account, thread).await?.is_some())
}
