use sqlx::PgConnection;

use super::{job_locked, stored, word};
use crate::work::jobs::{Error, Job, ModelBudget, placement::Offer};

pub(in crate::work::jobs) async fn next(
    conn: &mut PgConnection,
    (offer, exclusive): (&Offer, bool),
    (reducing, ordinary): (&[&str], &[&str]),
    budget: Option<ModelBudget>,
) -> Result<Option<(Job, String)>, Error> {
    if reducing.is_empty() && ordinary.is_empty() {
        return Ok(None);
    }
    let budget = budget.unwrap_or(ModelBudget {
        memory_bytes: 0,
        disk_bytes: 0,
    });
    let advertised = |bytes| {
        // A model-only poll reports zero where no ordinary job capacity is advertised.
        if exclusive && bytes == 0 {
            i64::MAX
        } else {
            stored(bytes).unwrap_or(i64::MAX)
        }
    };
    let selected = sqlx::query_as(
        "SELECT id, actor FROM jobs.jobs
         WHERE kind = 'model' AND state = 'queued'
            AND (work_type = ANY($1) OR (work_type = ANY($8)
                AND limit_memory_bytes <= $9 AND limit_disk_bytes <= $10))
            AND (machine_id = $2 OR (machine_id IS NULL AND NOT $3))
            AND $2 <> ALL(refused_by)
            AND (os IS NULL OR os = $4) AND (architecture IS NULL OR architecture = $5)
            AND limit_memory_bytes <= $6 AND limit_disk_bytes <= $7
            AND coalesce(coalesce(parameters->>'format', CASE parameters->>'runtime' \
                WHEN 'anima_speech' THEN 'onnx_transducer' END) = ANY($11), true)
         ORDER BY CASE work_type WHEN 'model_drain' THEN 0 WHEN 'server_stop' THEN 1
            WHEN 'model_unload' THEN 2 ELSE 3 END, created_at, id
         LIMIT 1 FOR UPDATE SKIP LOCKED",
    )
    .bind(reducing)
    .bind(offer.device)
    .bind(offer.excluded)
    .bind(offer.os.as_ref().map(word).transpose()?)
    .bind(offer.architecture.as_ref().map(word).transpose()?)
    .bind(advertised(offer.memory_bytes))
    .bind(advertised(offer.disk_bytes))
    .bind(ordinary)
    .bind(stored(budget.memory_bytes).unwrap_or(i64::MAX))
    .bind(stored(budget.disk_bytes).unwrap_or(i64::MAX))
    .bind(offer.pull_formats())
    .fetch_optional(&mut *conn)
    .await?;
    let Some((id, actor)) = selected else {
        return Ok(None);
    };
    let job = job_locked(conn, id).await?.ok_or(Error::Unreadable)?;
    Ok(Some((job, actor)))
}

/// Latest report and work for this particular pull. The caller serializes requests
/// for the device before reading the queue and deciding which step to enqueue.
pub(crate) async fn serving_jobs(
    conn: &mut PgConnection,
    device: crate::ids::DeviceId,
    copy: crate::ids::CopyId,
    pull: crate::ids::JobId,
) -> Result<Vec<Job>, Error> {
    let ids = sqlx::query_scalar::<_, crate::ids::JobId>(
        "SELECT DISTINCT ON (work_type) id FROM jobs.jobs
         WHERE machine_id = $1 AND kind = 'model'
         AND (work_type = 'model_report' OR (work_type IN ('model_load','model_measure','model_keep','model_unload')
            AND parameters->>'copy' = $2 AND created_at >=
            (SELECT created_at FROM jobs.jobs WHERE id = $3)))
         ORDER BY work_type, created_at DESC, id DESC",
    )
    .bind(device)
    .bind(copy.to_string())
    .bind(pull)
    .fetch_all(&mut *conn)
    .await?;
    super::jobs_of(conn, &ids).await
}

/// Latest model report per requested device. Older daemons omit this member.
/// Restrict the rows before reading JSON and expire observations by both clocks.
///
/// # Errors
/// Returns the database error if the query fails.
pub async fn bandwidth(
    db: &sqlx::PgPool,
    devices: &[crate::ids::DeviceId],
    now: chrono::DateTime<chrono::Utc>,
) -> Result<
    std::collections::HashMap<crate::ids::DeviceId, daemon_core::wire::Bandwidth>,
    sqlx::Error,
> {
    if devices.is_empty() {
        return Ok(std::collections::HashMap::new());
    }
    let rows: Vec<(crate::ids::DeviceId, Option<serde_json::Value>)> = sqlx::query_as(
        "SELECT DISTINCT ON (machine_id) machine_id, result #> '{model,bandwidth}'
         FROM jobs.jobs
         WHERE work_type='model_report' AND state='done' AND machine_id = ANY($1)
           AND ended_at BETWEEN $2 AND $3
         ORDER BY machine_id, ended_at DESC, id DESC",
    )
    .bind(devices)
    .bind(now - chrono::TimeDelta::days(1))
    .bind(now)
    .fetch_all(db)
    .await?;
    Ok(rows
        .into_iter()
        .filter_map(|(device, value)| {
            let sample: daemon_core::wire::Bandwidth = serde_json::from_value(value?).ok()?;
            sample.fresh(now.timestamp()).then_some((device, sample))
        })
        .collect())
}
