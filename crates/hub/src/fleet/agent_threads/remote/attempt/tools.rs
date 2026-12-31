//! A human approves one immutable package the runner is currently missing.
//! A change of enrollment, account or offer invalidates pending consent.
use super::{Error, Owner, PgConnection};
use sqlx::PgPool;
use std::sync::LazyLock;

#[derive(Clone, serde::Deserialize, async_graphql::SimpleObject)]
pub(in crate::fleet) struct AgentThreadTool {
    name: String,
    version: String,
    source: String,
    sha256: String,
}

static PACKAGES: LazyLock<Vec<AgentThreadTool>> = LazyLock::new(|| {
    let entries: std::collections::BTreeMap<String, serde_json::Value> =
        serde_json::from_str(daemon_core::agents::packages::NATIVE).expect("compiled packages");
    entries
        .into_iter()
        .filter_map(|(key, mut row)| {
            let (name, platform) = key.split_once('-')?;
            if !matches!(name, "codex" | "claude")
                || !platform.starts_with("darwin-") && !platform.starts_with("linux-")
            {
                return None;
            }
            row["name"] = serde_json::json!(name);
            serde_json::from_value(row).ok()
        })
        .collect()
});

pub(in crate::fleet) async fn exchange(
    conn: &mut PgConnection,
    owner: Owner,
    (missing, native): (&[String], i16),
    idle: bool,
) -> Result<Option<String>, Error> {
    let known: Vec<_> = missing
        .iter()
        .take(2)
        .filter(|id| PACKAGES.iter().any(|pkg| pkg.sha256 == **id))
        .collect();
    let granted: Option<String> = sqlx::query_scalar(
        "SELECT o.reviewed_tool FROM agent_threads.start_offers o JOIN metrics.daemons d USING(device_id)
         WHERE o.device_id=$1 AND o.account_id=$2 AND o.enabled AND o.tools_enrollment=d.threshold_enrollment_generation
           AND o.reviewed_until>clock_timestamp() AND o.reviewed_tool=ANY($3) AND d.expires_at>clock_timestamp()
           AND NOT EXISTS (SELECT FROM jobs.machines m WHERE m.device_id=$1 AND
             (m.off_by_operator OR m.off_until>clock_timestamp())) FOR UPDATE OF o")
        .bind(owner.device).bind(owner.account).bind(&known).fetch_optional(&mut *conn).await?;
    sqlx::query(
        "UPDATE agent_threads.start_offers o SET missing_tools=$2, native_profile=$4,
        tools_enrollment=d.threshold_enrollment_generation,
        reviewed_tool=CASE WHEN $3 THEN NULL ELSE o.reviewed_tool END
        FROM metrics.daemons d WHERE d.device_id=o.device_id AND o.device_id=$1",
    )
    .bind(owner.device)
    .bind(&known)
    .bind(idle || granted.is_none())
    .bind(native)
    .execute(conn)
    .await?;
    Ok(granted.filter(|_| idle))
}

pub(in crate::fleet) async fn available(
    db: &PgPool,
    owner: Owner,
) -> Result<Vec<AgentThreadTool>, Error> {
    let offered: Option<Vec<String>> = sqlx::query_scalar(
        "SELECT o.missing_tools FROM agent_threads.start_offers o JOIN metrics.daemons d USING(device_id)
         WHERE o.device_id=$1 AND o.account_id=$2 AND o.enabled AND o.tools_enrollment=d.threshold_enrollment_generation
         AND least(o.expires_at,d.expires_at)>clock_timestamp()")
        .bind(owner.device).bind(owner.account).fetch_optional(db).await?;
    let ids = offered.unwrap_or_default();
    Ok(PACKAGES
        .iter()
        .filter(|row| ids.contains(&row.sha256))
        .cloned()
        .collect())
}

pub(in crate::fleet) async fn approve(
    db: &PgPool,
    owner: Owner,
    digest: &str,
) -> Result<bool, Error> {
    if !PACKAGES.iter().any(|row| row.sha256 == digest) {
        return Err(Error::malformed());
    }
    let result = sqlx::query("UPDATE agent_threads.start_offers o SET reviewed_tool=$3,
        reviewed_until=clock_timestamp()+interval '90 seconds'
        FROM metrics.daemons d WHERE o.device_id=$1 AND d.device_id=$1 AND o.account_id=$2 AND o.enabled
        AND o.tools_enrollment=d.threshold_enrollment_generation AND $3=ANY(o.missing_tools)
        AND least(o.expires_at,d.expires_at)>clock_timestamp()
        AND (o.reviewed_tool IS NULL OR o.reviewed_tool=$3 OR o.reviewed_until<=clock_timestamp())")
        .bind(owner.device).bind(owner.account).bind(digest).execute(db).await?;
    Ok(result.rows_affected() == 1)
}

/// Whether the last offer of `device` says that it can give a run the tools of a lead (WKS-049).
pub(in crate::fleet) async fn gives_lead_tools(
    db: &PgPool,
    device: uuid::Uuid,
) -> Result<bool, sqlx::Error> {
    let given: Option<bool> = sqlx::query_scalar(
        "SELECT enabled AND lead_tools FROM agent_threads.start_offers WHERE device_id = $1",
    )
    .bind(device)
    .fetch_optional(db)
    .await?;
    Ok(given.unwrap_or(false))
}
