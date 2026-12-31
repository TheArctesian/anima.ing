//! What a computer offers to run: its folders, its models and the tools of a lead.

use chrono::{DateTime, Utc};
use sqlx::PgConnection;

use super::super::{Error, Owner, Pair, store};

/// What the Anima.ing of a computer says that it can do; an older one says nothing.
#[derive(Clone, Copy, Default, serde::Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub(in crate::fleet) struct Abilities {
    /// It gives a run the tools of the lead of a workstream (WKS-049).
    pub lead_tools: bool,
    /// It ends a thread with each thread below it (WKS-058).
    pub tree_stops: bool,
}

pub(in crate::fleet) async fn replace_targets(
    conn: &mut PgConnection,
    owner: Owner,
    (pairs, enabled, models, can): (&[Pair], bool, &[String], Abilities),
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
        "INSERT INTO agent_threads.start_offers (device_id, account_id, pairs, expires_at, enabled, local_models, lead_tools, tree_stops)
         VALUES ($1,$2,$3,$4,$5,$6,$7,$8) ON CONFLICT (device_id) DO UPDATE SET
         reviewed_tool = CASE WHEN start_offers.account_id=EXCLUDED.account_id AND EXCLUDED.enabled
             AND start_offers.expires_at > clock_timestamp() THEN start_offers.reviewed_tool END,
         account_id = EXCLUDED.account_id, pairs = EXCLUDED.pairs, expires_at = EXCLUDED.expires_at,
         enabled = EXCLUDED.enabled, local_models = EXCLUDED.local_models,
         lead_tools = EXCLUDED.lead_tools, tree_stops = EXCLUDED.tree_stops",
    )
    .bind(owner.device)
    .bind(owner.account)
    .bind(serde_json::to_value(pairs)?)
    .bind(at + store::FRESH)
    .bind(enabled)
    .bind(models)
    .bind(can.lead_tools)
    .bind(can.tree_stops)
    .execute(conn)
    .await?;
    Ok(())
}
