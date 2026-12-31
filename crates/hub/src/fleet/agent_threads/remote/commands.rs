mod closing;
pub(super) mod delivery;
mod live_stop;
mod naming;
mod standing;
mod trees;

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::{PgConnection, PgPool};
use subtle::ConstantTimeEq as _;
use uuid::Uuid;

pub(in crate::fleet) use delivery::{poll, result};
pub(in crate::fleet) use live_stop::LiveStop;
pub(super) use live_stop::pick;
pub(crate) use standing::Stopping;
pub(in crate::fleet::agent_threads) use standing::stop;

use super::{
    Actor, Error, MutationPace, Owner,
    admission::KEY,
    audit,
    control::{self, Action, Answer, StopTarget},
    pace::{Caller, Lane},
    store,
};

const CONTENT_LIMIT: usize = 64 * 1024;

#[derive(Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub(in crate::fleet) enum Payload {
    Prompt {
        prompt: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        files: Option<Uuid>,
    },
    Answer {
        process: String,
        revision: i64,
        request: String,
        answer: Answer,
    },
    Stop {
        target: StopTarget,
    },
    /// The end of a thread and of each thread below it, also when the thread itself ended before
    /// (WKS-058). Only the hub makes it, for a launch that the person stopped with its workstream.
    StopTree,
    /// A stop by the thread alone (R-773): the hub takes the target from the live offer,
    /// so the caller never sees a process ID. Only the request has this form; the command that
    /// the hub stores and delivers is `Stop`.
    StopLive {
        stop: LiveStop,
    },
}

impl Payload {
    pub(super) const fn kind(&self) -> &'static str {
        match self {
            Self::Prompt { .. } => "prompt",
            Self::Answer { .. } => "answer",
            Self::Stop { .. } | Self::StopTree | Self::StopLive { .. } => "stop",
        }
    }

    pub(super) const fn lane(&self) -> Lane {
        match self {
            Self::Prompt { .. } => Lane::Prompt,
            Self::Answer { .. } => Lane::Answer,
            Self::Stop { .. } | Self::StopTree | Self::StopLive { .. } => Lane::Stop,
        }
    }

    pub(super) fn validate(&self) -> Result<(), Error> {
        match self {
            Self::Prompt { prompt, .. } if !valid_prompt(prompt) => Err(Error::malformed()),
            Self::Answer { .. } if serde_json::to_vec(self)?.len() > CONTENT_LIMIT => {
                Err(Error::Refused("invalid_answer"))
            }
            _ => Ok(()),
        }
    }
}

pub(in crate::fleet) fn valid_prompt(prompt: &str) -> bool {
    !prompt.trim().is_empty()
        && prompt.len() <= CONTENT_LIMIT
        && !prompt.contains('\0')
        && serde_json::to_vec(prompt).is_ok_and(|encoded| encoded.len() <= CONTENT_LIMIT)
}

#[derive(Serialize, sqlx::FromRow)]
pub(in crate::fleet) struct CommandReceipt {
    #[sqlx(rename = "command_id")]
    pub command: String,
    pub state: String,
    pub cause: Option<String>,
}

pub(in crate::fleet) async fn admit(
    (db, actor, (pace, caller)): (&PgPool, Actor, (&MutationPace, Caller)),
    account: Uuid,
    (command, thread): (&str, Uuid),
    payload: Payload,
) -> Result<CommandReceipt, Error> {
    if command.is_empty() || command.len() > 256 || command.chars().any(char::is_control) {
        return Err(Error::malformed());
    }
    let mut tx = db.begin().await?;
    store::lock_id(&mut tx, account, command).await?;
    let receipt = if let Some(prior) = retry(&mut tx, account, (command, thread), &payload).await? {
        prior
    } else {
        pace.admit(account, (caller, payload.lane()))?;
        let device = control::thread_device(&mut *tx, thread).await?;
        store::lock_device(&mut tx, device).await?;
        let at = store::now(&mut tx).await?;
        let owner = Owner { account, device };
        let receipt = admit_new(&mut tx, (owner, at), (command, thread), &payload).await?;
        audit::write(&mut tx, (owner, at), actor, (crate::fleet::events::AuditAction::Create,
            serde_json::json!({"thread": thread, "action": payload.kind(), "outcome": "waiting"}))).await?;
        receipt
    };
    tx.commit().await?;
    Ok(receipt)
}

async fn retry(
    conn: &mut PgConnection,
    account: Uuid,
    (command, thread): (&str, Uuid),
    payload: &Payload,
) -> Result<Option<CommandReceipt>, Error> {
    let row: Option<(Option<Uuid>, Vec<u8>, i16)> = sqlx::query_as(
        "SELECT device_id, fingerprint, key_version FROM agent_threads.remote_commands
         WHERE account_id = $1 AND command_id = $2",
    )
    .bind(account)
    .bind(command)
    .fetch_optional(&mut *conn)
    .await?;
    let Some((device, fingerprint, key)) = row else {
        return Ok(None);
    };
    let digest = store::fingerprint(conn, key, "command", &(thread, payload)).await?;
    if !bool::from(fingerprint.as_slice().ct_eq(digest.as_slice())) {
        return Err(Error::Refused("COMMAND_CONFLICT"));
    }
    let Some(device) = device else {
        return receipt(conn, account, command).await.map(Some);
    };
    store::lock_receipt_device(conn, device).await?;
    let at = store::now(conn).await?;
    store::expire_waiting(conn, device, at).await?;
    receipt(conn, account, command).await.map(Some)
}

async fn admit_new(
    conn: &mut PgConnection,
    (owner, at): (Owner, DateTime<Utc>),
    (command, thread): (&str, Uuid),
    payload: &Payload,
) -> Result<CommandReceipt, Error> {
    payload.validate()?;
    let row = control::bound(conn, owner, thread, at)
        .await?
        .ok_or(Error::Refused("thread_unknown"))?;
    if matches!(payload, Payload::Prompt { .. }) && row.stop_asked_at.is_some() {
        return Err(Error::Refused("thread_ended"));
    }
    // The retry identity is the request as the caller sent it, also for a stop by the thread.
    let fingerprint = store::fingerprint(conn, KEY, "command", &(thread, payload)).await?;
    let resolved = live_stop::resolve(conn, (owner, at), row.id, payload).await?;
    let payload = resolved.as_ref().unwrap_or(payload);
    check_offer(conn, (owner, at), row.id, payload).await?;
    store::expire_waiting(conn, owner.device, at).await?;
    if matches!(payload, Payload::Stop { .. }) {
        closing::cancel_prompts(conn, owner, row.id).await?;
    }
    store::capacity(
        conn,
        owner.device,
        matches!(payload, Payload::Prompt { .. }),
    )
    .await?;
    insert(conn, (owner, row.id, command, at), payload, fingerprint).await?;
    receipt(conn, owner.account, command).await
}

async fn check_offer(
    conn: &mut PgConnection,
    (owner, at): (Owner, DateTime<Utc>),
    launch: Uuid,
    payload: &Payload,
) -> Result<(), Error> {
    let offer = control::live(conn, owner, launch, at).await?;
    if !offer.is_some_and(|offer| offered(&offer, payload)) {
        return Err(Error::Refused(match payload {
            Payload::Prompt { .. } => "thread_unknown",
            Payload::Answer { .. } => "invalid_answer",
            Payload::Stop { .. } | Payload::StopTree | Payload::StopLive { .. } => "target_stale",
        }));
    }
    if matches!(payload, Payload::Prompt { .. }) {
        if store::blocked(conn, owner.device, at).await? {
            return Err(Error::Refused("WORK_OFF"));
        }
        if !delivery::prompt_on(conn, owner, at).await? {
            return Err(Error::Refused("threads_off"));
        }
    }
    Ok(())
}

pub(super) fn offered(offer: &control::Offer, payload: &Payload) -> bool {
    match payload {
        Payload::Prompt { .. } => offer.actions.contains(&Action::Prompt),
        Payload::Answer {
            process,
            revision,
            request,
            answer,
        } => offer.accepts_answer((process, *revision, request), answer),
        Payload::Stop { target } => {
            offer.actions.contains(&Action::Stop) && offer.stop_targets.contains(target)
        }
        Payload::StopTree | Payload::StopLive { .. } => false,
    }
}

pub(super) async fn insert_first(
    conn: &mut PgConnection,
    (owner, launch, first): (Owner, Uuid, Uuid),
    (prompt, files): (&str, Option<Uuid>),
    at: DateTime<Utc>,
) -> Result<(), Error> {
    let payload = Payload::Prompt {
        prompt: prompt.to_owned(),
        files,
    };
    let fingerprint = store::fingerprint(conn, KEY, "first-prompt", &(launch, &payload)).await?;
    insert(
        conn,
        (owner, launch, &first.to_string(), at),
        &payload,
        fingerprint,
    )
    .await
}

async fn insert(
    conn: &mut PgConnection,
    (owner, launch, command, at): (Owner, Uuid, &str, DateTime<Utc>),
    payload: &Payload,
    fingerprint: Vec<u8>,
) -> Result<(), Error> {
    let bytes: i32 = sqlx::query_scalar(
        "INSERT INTO agent_threads.remote_commands (
             account_id, command_id, device_id, launch_id, kind, payload, fingerprint,
             key_version, state, created_at, deadline
         ) VALUES ($1,$2,$3,$4,$5,$6,$7,$8,'waiting',$9,$10)
          RETURNING pg_column_size(ROW(account_id, command_id, device_id, launch_id,
                                      fingerprint, key_version, kind, deadline))",
    )
    .bind(owner.account)
    .bind(command)
    .bind(owner.device)
    .bind(launch)
    .bind(payload.kind())
    .bind(serde_json::to_value(payload)?)
    .bind(fingerprint)
    .bind(KEY)
    .bind(at)
    .bind(at + store::TEN_MINUTES)
    .fetch_one(&mut *conn)
    .await?;
    if let Payload::Prompt {
        files: Some(batch), ..
    } = payload
    {
        super::files::bind(conn, owner, *batch, command).await?;
    }
    store::reserve_record(conn, KEY, bytes).await
}

pub(in crate::fleet) async fn command_receipt(
    db: &PgPool,
    account: Uuid,
    id: &str,
) -> Result<CommandReceipt, Error> {
    let mut tx = db.begin().await?;
    let device: Option<Option<Uuid>> = sqlx::query_scalar(
        "SELECT device_id FROM agent_threads.remote_commands WHERE account_id = $1 AND command_id = $2",
    )
    .bind(account)
    .bind(id)
    .fetch_optional(&mut *tx)
    .await?;
    // A command of a thread on the hub has no device to lock (R-780).
    if let Some(device) = device.ok_or(Error::Refused("COMMAND_UNKNOWN"))? {
        store::lock_receipt_device(&mut tx, device).await?;
        let at = store::now(&mut tx).await?;
        store::expire_waiting(&mut tx, device, at).await?;
    }
    let receipt = receipt(&mut tx, account, id).await?;
    tx.commit().await?;
    Ok(receipt)
}

pub(super) async fn receipt(
    conn: &mut PgConnection,
    account: Uuid,
    id: &str,
) -> Result<CommandReceipt, Error> {
    sqlx::query_as(
        "SELECT command_id, state, cause FROM agent_threads.remote_commands
         WHERE account_id = $1 AND command_id = $2",
    )
    .bind(account)
    .bind(id)
    .fetch_optional(conn)
    .await?
    .ok_or(Error::Refused("COMMAND_UNKNOWN"))
}
