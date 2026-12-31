//! What a computer offers to run: its folders, its models and the tools of a lead.

use chrono::{DateTime, Utc};
use sqlx::PgConnection;

use super::super::{Error, Owner, Pair, store};

pub(in crate::fleet) async fn replace_targets(
    conn: &mut PgConnection,
    owner: Owner,
    (pairs, enabled, models, lead_tools): (&[Pair], bool, &[String], bool),
    at: DateTime<Utc>,
) -> Result<(), Error> {
    let models = if enabled && !pairs.is_empty() {
        models
    } else {
        &[]
    };
    if pairs.iter().any(|pair| !pair.valid())
        || models.len() > 128
        || models
            .iter()
            .any(|id| !super::super::model::valid_local_model(id))
    {
        return Err(Error::malformed());
    }
    sqlx::query(
        "INSERT INTO agent_threads.start_offers (device_id, account_id, pairs, expires_at, enabled, local_models, lead_tools)
         VALUES ($1,$2,$3,$4,$5,$6,$7) ON CONFLICT (device_id) DO UPDATE SET
         reviewed_tool = CASE WHEN start_offers.account_id=EXCLUDED.account_id AND EXCLUDED.enabled
             AND start_offers.expires_at > clock_timestamp() THEN start_offers.reviewed_tool END,
         account_id = EXCLUDED.account_id, pairs = EXCLUDED.pairs, expires_at = EXCLUDED.expires_at,
         enabled = EXCLUDED.enabled, local_models = EXCLUDED.local_models,
         lead_tools = EXCLUDED.lead_tools",
    )
    .bind(owner.device)
    .bind(owner.account)
    .bind(serde_json::to_value(pairs)?)
    .bind(at + store::FRESH)
    .bind(enabled)
    .bind(models)
    .bind(lead_tools)
    .execute(conn)
    .await?;
    Ok(())
}
