//! Append-only model usage metadata. Canonical catalog names and fixed codes are the only text
//! stored. The bound credential supplies the computer, and a replay cannot overwrite a record.

use std::collections::BTreeSet;

use async_graphql::{ID, InputObject};
use chrono::{DateTime, Utc};
use sha2::{Digest, Sha256};
use sqlx::PgConnection;
use uuid::Uuid;

use crate::ids::DeviceId;

mod dispatch;

const MAX_RECORDS: usize = 100;

#[derive(InputObject)]
pub struct ModelUseInput {
    id: ID,
    started_at: DateTime<Utc>,
    duration_ms: i64,
    first_byte_ms: Option<i64>,
    endpoint: String,
    model: String,
    resolved: Option<ModelUseResolvedInput>,
    node: Option<ID>,
    choice: Option<String>,
    waited_ms: i64,
    input_tokens: Option<i64>,
    output_tokens: Option<i64>,
    decode_ms: Option<i64>,
    placement_version: Option<i32>,
    dispatch: Option<dispatch::ModelDispatchInput>,
    outcome: String,
}

#[derive(InputObject)]
pub struct ModelUseResolvedInput {
    model: String,
    tag: String,
    copy: ID,
}

#[derive(Debug, thiserror::Error)]
pub(super) enum Error {
    #[error("Usage records must have a new UUIDv7, fixed codes, and valid counts and durations.")]
    Record,
    #[error("A usage batch must have 1 to 100 unique records.")]
    Batch,
    #[error("The reported node must be the device of the model address.")]
    Node,
    #[error("The resolved model, tag and copy do not identify a copy on the reported node.")]
    Copy,
    #[error("The dropped count must be zero or positive.")]
    Dropped,
    #[error("The usage records could not be written.")]
    Database(#[from] sqlx::Error),
}

impl ModelUseInput {
    fn id(&self) -> Result<Uuid, Error> {
        self.id
            .parse::<Uuid>()
            .ok()
            .filter(|id| id.get_version_num() == 7)
            .ok_or(Error::Record)
    }

    fn node(&self, device: DeviceId) -> Result<Option<Uuid>, Error> {
        self.node
            .as_ref()
            .map(|node| {
                let id = node.parse::<DeviceId>().map_err(|_| Error::Node)?;
                if id != device {
                    return Err(Error::Node);
                }
                Ok(Uuid::from(id))
            })
            .transpose()
    }

    fn elapsed(&self, now: DateTime<Utc>) -> Option<i64> {
        // Delayed batches no longer have a reliable live placement. A JSON
        // response records its first byte at completion, so only native
        // timings can qualify it. A stream can also use its post-first-byte time.
        let age = (now - self.started_at).num_milliseconds();
        let lag = age.saturating_sub(self.duration_ms);
        if self.outcome != "done"
            || !(16..=131_072).contains(&self.output_tokens?)
            || !(-30_000..=60_000).contains(&lag)
        {
            return None;
        }
        let elapsed = match self.decode_ms {
            Some(ms) => ms,
            None => self.duration_ms.checked_sub(self.first_byte_ms?)?,
        };
        (100..=self.duration_ms.checked_sub(self.waited_ms)?)
            .contains(&elapsed)
            .then_some(elapsed)
    }

    fn check(&self) -> Result<(), Error> {
        let duration = 0..=self.duration_ms;
        if !matches!(
            self.endpoint.as_str(),
            "chat_completions" | "messages" | "responses"
        ) || self
            .choice
            .as_deref()
            .is_some_and(|choice| !matches!(choice, "named" | "loaded" | "most_free_memory"))
            || !valid_outcome(&self.outcome)
            || !duration.contains(&self.waited_ms)
            || self
                .first_byte_ms
                .is_some_and(|first| !duration.contains(&first))
            || self.input_tokens.is_some_and(|tokens| tokens < 0)
            || self.output_tokens.is_some_and(|tokens| tokens < 0)
        {
            return Err(Error::Record);
        }
        Ok(())
    }
}

fn valid_outcome(outcome: &str) -> bool {
    matches!(
        outcome,
        "done"
            | "cancelled"
            | "failed"
            | "model_unknown"
            | "no_validated_copy"
            | "node_unknown"
            | "node_ambiguous"
            | "node_remote"
            | "node_off"
            | "policy_stops"
            | "does_not_fit"
            | "memory_busy"
            | "load_failed"
            | "wait_timeout"
            | "queue_full"
            | "node_unreachable"
            | "hub_unreachable"
            | "endpoint_unsupported"
            | "wait_refused"
            | "request_known"
    )
}

pub(super) async fn append(
    conn: &mut PgConnection,
    device: DeviceId,
    (records, dropped): (Vec<ModelUseInput>, i32),
    (now, feed): (DateTime<Utc>, &crate::fleet::metrics::Feed),
) -> Result<(), Error> {
    if records.is_empty() || records.len() > MAX_RECORDS {
        return Err(Error::Batch);
    }
    if dropped < 0 {
        return Err(Error::Dropped);
    }
    let mut ids = BTreeSet::new();
    for record in records {
        record.check()?;
        let id = record.id()?;
        if !ids.insert(id) {
            return Err(Error::Batch);
        }
        let node = record.node(device)?;
        let local = record
            .resolved
            .as_ref()
            .and_then(|r| r.copy.parse().ok())
            .is_some_and(|copy| feed.pools.placement(device, copy, now).is_none());
        let legacy = record.placement_version.is_none() && record.dispatch.is_none();
        let stamped = record
            .dispatch
            .as_ref()
            .filter(|d| record.placement_version == Some(1) && d.valid());
        let local = local && (legacy || stamped.is_some_and(dispatch::ModelDispatchInput::local));
        let timing = local.then(|| record.elapsed(now)).flatten();
        insert(conn, (Uuid::from(device), id, node), record, timing).await?;
    }
    if dropped > 0 {
        let mut batch = Sha256::new();
        for id in ids {
            batch.update(id.as_bytes());
        }
        sqlx::query(
            "INSERT INTO compute.model_address_usage_drops (computer_id, batch_hash, dropped, reported_at)
             VALUES ($1, $2, $3, $4) ON CONFLICT (computer_id, batch_hash) DO NOTHING",
        )
        .bind(Uuid::from(device))
        .bind(batch.finalize().as_slice())
        .bind(dropped)
        .bind(now)
        .execute(conn)
        .await?;
    }
    Ok(())
}

async fn insert(
    conn: &mut PgConnection,
    (device, id, node): (Uuid, Uuid, Option<Uuid>),
    record: ModelUseInput,
    timing: Option<i64>,
) -> Result<(), Error> {
    // An accepted ID remains an acknowledgement after library or copy changes. Never replace its data.
    let existing: bool = sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM compute.model_address_uses WHERE id = $1 AND computer_id = $2)")
        .bind(id).bind(device).fetch_one(&mut *conn).await?;
    if existing {
        return Ok(());
    }
    let dispatch = record
        .dispatch
        .as_ref()
        .filter(|d| record.placement_version == Some(1) && d.valid())
        .map(|d| {
            d.value(
                record.decode_ms.is_some(),
                record.decode_ms.filter(|ms| {
                    (100..=record.duration_ms.saturating_sub(record.waited_ms)).contains(ms)
                }),
            )
        });
    let (model, tag, copy) = if let Some(resolved) = record.resolved {
        match checked_copy(conn, node, &resolved).await? {
            Some(copy) => (Some(resolved.model), Some(resolved.tag), Some(copy)),
            None => (None, None, None),
        }
    } else {
        (None, None, None)
    };
    sqlx::query(
        "INSERT INTO compute.model_address_uses (
            id, computer_id, started_at, duration_ms, first_byte_ms, endpoint, model,
            resolved_model, tag, copy_id, node_id, choice, waited_ms, input_tokens, output_tokens, outcome, local_decode_ms, dispatch
         ) VALUES ($1, $2, $3, $4, $5, $6, CASE WHEN EXISTS (
             SELECT 1 FROM compute.models WHERE name = $7
             UNION ALL SELECT 1 FROM compute.aliases WHERE alias = $7
         ) THEN $7 ELSE 'unknown' END, $8, $9, $10, $11, $12, $13, $14, $15, $16, $17, $18)
         ON CONFLICT (id) DO NOTHING",
    )
    .bind(id).bind(device).bind(record.started_at).bind(record.duration_ms)
    .bind(record.first_byte_ms).bind(record.endpoint).bind(record.model)
    .bind(model).bind(tag).bind(copy).bind(node).bind(record.choice).bind(record.waited_ms)
    .bind(record.input_tokens).bind(record.output_tokens).bind(record.outcome).bind(copy.and(timing)).bind(copy.and(dispatch))
    .execute(conn).await?;
    Ok(())
}

async fn checked_copy(
    conn: &mut PgConnection,
    node: Option<Uuid>,
    resolved: &ModelUseResolvedInput,
) -> Result<Option<Uuid>, Error> {
    let owner = node.ok_or(Error::Copy)?;
    let id = resolved.copy.parse::<Uuid>().map_err(|_| Error::Copy)?;
    let row = sqlx::query_as::<_, (Uuid, String, String)>(
        "SELECT device_id, model, tag FROM compute.copies WHERE id = $1",
    )
    .bind(id)
    .fetch_optional(conn)
    .await?;
    // The old copy can disappear before its usage batch arrives. Keep the counters, and
    // never store names or a copy ID that the hub can no longer verify.
    match row {
        Some((device, model, tag))
            if device == owner && model == resolved.model && tag == resolved.tag =>
        {
            Ok(Some(id))
        }
        Some(_) => Err(Error::Copy),
        None => Ok(None),
    }
}
