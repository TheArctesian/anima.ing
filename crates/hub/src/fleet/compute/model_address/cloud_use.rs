//! The record of a request for a cloud model, which the hub carried itself (MGW-012). It is a row
//! of the one record of use (RTR-037), with the provider and with no copy and no node.

use chrono::{DateTime, Utc};
use sqlx::PgPool;
use uuid::Uuid;

use crate::ids::DeviceId;

/// Counts, times, fixed codes, and the names that the operator chose. Never a part of a request.
pub(crate) struct CloudUse {
    pub computer: DeviceId,
    pub started_at: DateTime<Utc>,
    pub duration_ms: i64,
    pub first_byte_ms: Option<i64>,
    pub endpoint: &'static str,
    /// `None` when no connected provider offers the model that was asked for.
    pub upstream: Option<String>,
    pub model: Option<String>,
    pub input_tokens: Option<i64>,
    pub output_tokens: Option<i64>,
    /// Parts of `input_tokens`, each with its own price; `None` when the provider did not say.
    pub cache_read_tokens: Option<i64>,
    pub cache_write_tokens: Option<i64>,
    pub outcome: &'static str,
}

pub(crate) async fn record(db: &PgPool, used: &CloudUse) -> Result<(), sqlx::Error> {
    // A computer that left in the meantime keeps no record.
    sqlx::query(
        "INSERT INTO compute.model_address_uses (
            id, computer_id, started_at, duration_ms, first_byte_ms, endpoint, model, upstream,
            waited_ms, input_tokens, output_tokens, outcome, cache_read_tokens, cache_write_tokens
         ) SELECT $1, id, $3, $4, $5, $6, $7, $8, 0, $9, $10, $11, $12, $13
         FROM devices.devices WHERE id = $2",
    )
    .bind(Uuid::now_v7())
    .bind(Uuid::from(used.computer))
    .bind(used.started_at)
    .bind(used.duration_ms)
    .bind(used.first_byte_ms)
    .bind(used.endpoint)
    .bind(used.model.as_deref().unwrap_or("unknown"))
    .bind(&used.upstream)
    .bind(used.input_tokens)
    .bind(used.output_tokens)
    .bind(used.outcome)
    .bind(used.cache_read_tokens)
    .bind(used.cache_write_tokens)
    .execute(db)
    .await
    .map(drop)
}
