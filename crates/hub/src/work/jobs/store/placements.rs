use std::collections::HashMap;

use chrono::{DateTime, Utc};
use daemon_core::model_work::names::{Format, Word as _};
use daemon_core::wire::{Claim, Switch, WorkKind};
use sqlx::PgConnection;

use super::{count, read_word, stored, word};
use crate::{
    ids::{DeviceId, JobId, ProjectId},
    work::jobs::{
        Error,
        claiming::scope,
        hosting,
        placement::{Offer, Verdict},
        reasons::Decision,
    },
};

fn words<T: serde::Serialize>(all: &[T]) -> Result<Vec<String>, Error> {
    all.iter().map(word).collect()
}

/// A word of a newer daemon is dropped, so it fits no job.
fn known<T: serde::de::DeserializeOwned>(all: &[String]) -> Vec<T> {
    all.iter().filter_map(|text| read_word(text).ok()).collect()
}

/// `None` for a claim of other work, which says nothing of the models. A word that this hub does not know is left out.
fn said_formats(claim: &Claim) -> Option<Vec<&'static str>> {
    claim.kinds.contains(&WorkKind::Model).then(|| {
        Format::ALL
            .iter()
            .map(|format| format.as_str())
            .filter(|format| claim.model_formats.iter().any(|said| said == format))
            .collect()
    })
}

/// Keeps what the claim says, and what it does not speak for ([`scope`]). Answers whether the
/// offer of container work of a separate claim still stands.
pub(in crate::work::jobs) async fn save_said(
    conn: &mut PgConnection,
    (device, name): (DeviceId, &str),
    claim: &Claim,
    now: DateTime<Utc>,
) -> Result<bool, Error> {
    let hosts = hosting::can_take(claim);
    let types: Vec<_> = claim
        .types
        .iter()
        .copied()
        .filter(|kind| hosts || !hosting::is_queued(*kind))
        .collect();
    let keeps_jobs = claim.switch == Switch::On && !scope::covers_jobs(claim);
    let stands = sqlx::query_scalar(
        "UPDATE jobs.machines SET name = $2, os = $5, architecture = $6, \
         types = $3 || ARRAY(SELECT kept FROM unnest(types) AS kept WHERE CASE \
           WHEN kept = ANY($14) THEN $12 AND coalesce(applications_on_at >= $13, false) \
           ELSE $15 END), \
         kinds = $4 || ARRAY(SELECT kept FROM unnest(kinds) AS kept WHERE CASE \
           WHEN kept = 'host' THEN $12 AND coalesce(applications_on_at >= $13, false) \
           ELSE $15 END), \
         free_slots = CASE WHEN $15 THEN free_slots ELSE $7 END, \
         free_memory_bytes = CASE WHEN $15 THEN free_memory_bytes ELSE $8 END, \
         free_disk_bytes = CASE WHEN $15 THEN free_disk_bytes ELSE $9 END, \
         build_recipes = CASE WHEN $15 THEN build_recipes ELSE $10 END, \
         model_formats = coalesce($16, model_formats), \
         applications_on_at = CASE WHEN $11 THEN last_claim_at ELSE applications_on_at END \
         WHERE device_id = $1 \
         RETURNING $12 AND coalesce(applications_on_at >= $13, false)",
    )
    .bind(device)
    .bind(name)
    .bind(words(&types)?)
    .bind(words(&claim.kinds)?)
    .bind(word(&claim.os)?)
    .bind(word(&claim.architecture)?)
    .bind(i64::from(claim.free.slots))
    .bind(stored(claim.free.memory_bytes)?)
    .bind(stored(claim.free.disk_bytes)?)
    .bind(serde_json::to_value(&claim.build_recipes).map_err(|_| Error::Unreadable)?)
    .bind(hosts)
    .bind(!scope::covers_hosting(claim))
    .bind(now - scope::HOSTING_KEPT)
    .bind(words(&hosting::TYPES)?)
    .bind(keeps_jobs)
    .bind(said_formats(claim))
    .fetch_one(conn)
    .await?;
    Ok(stands)
}

type OfferRow = (
    DeviceId,
    Vec<String>,
    Vec<String>,
    String,
    String,
    i64,
    i64,
    bool,
    serde_json::Value,
    Vec<String>,
);

fn offer(
    (device, types, kinds, os, architecture, memory, disk, excluded, recipes, formats): OfferRow,
) -> Result<Offer, Error> {
    Ok(Offer {
        build_recipes: serde_json::from_value(recipes).map_err(|_| Error::Unreadable)?,
        model_formats: formats,
        device,
        types: known(&types),
        kinds: known(&kinds),
        os: read_word(&os).ok(),
        architecture: read_word(&architecture).ok(),
        memory_bytes: count(memory)?,
        disk_bytes: count(disk)?,
        excluded,
    })
}

const SELECT_OFFER: &str = "SELECT device_id, types, kinds, os, architecture, free_memory_bytes, \
     free_disk_bytes, excluded, build_recipes, model_formats FROM jobs.machines ";

/// `None` before the machine's first claim.
pub(in crate::work::jobs) async fn offer_of(
    conn: &mut PgConnection,
    device: DeviceId,
) -> Result<Option<Offer>, Error> {
    let sql = format!("{SELECT_OFFER}WHERE device_id = $1");
    let row: Option<OfferRow> = sqlx::query_as(&sql)
        .bind(device)
        .fetch_optional(conn)
        .await?;
    row.map(offer).transpose()
}

pub(in crate::work::jobs) async fn others_asking(
    conn: &mut PgConnection,
    device: DeviceId,
    (since, now): (DateTime<Utc>, DateTime<Utc>),
) -> Result<Vec<Offer>, Error> {
    let sql = format!(
        "{SELECT_OFFER}WHERE device_id <> $1 AND last_claim_at >= $2 AND switch = 'on' \
         AND NOT unclean AND free_slots >= 1 AND NOT off_by_operator \
         AND (off_until IS NULL OR off_until <= $3) ORDER BY device_id"
    );
    let rows: Vec<OfferRow> = sqlx::query_as(&sql)
        .bind(device)
        .bind(since)
        .bind(now)
        .fetch_all(conn)
        .await?;
    rows.into_iter().map(offer).collect()
}

pub(in crate::work::jobs) async fn pins(
    conn: &mut PgConnection,
) -> Result<HashMap<ProjectId, DeviceId>, Error> {
    let rows: Vec<(ProjectId, DeviceId)> =
        sqlx::query_as("SELECT project_id, device_id FROM jobs.project_machines")
            .fetch_all(conn)
            .await?;
    Ok(rows.into_iter().collect())
}

/// `false` when there is no such device; nothing is written then.
pub(in crate::work::jobs) async fn pin(
    conn: &mut PgConnection,
    project: ProjectId,
    device: DeviceId,
) -> Result<Option<bool>, Error> {
    let (exists, changed): (bool, bool) = sqlx::query_as(
        "WITH target AS (SELECT id FROM devices.devices WHERE id=$2),
         changed AS (
            INSERT INTO jobs.project_machines AS pins (project_id, device_id)
            SELECT $1,id FROM target
            ON CONFLICT (project_id) DO UPDATE SET device_id=EXCLUDED.device_id
                WHERE pins.device_id IS DISTINCT FROM EXCLUDED.device_id
            RETURNING device_id
         )
         SELECT EXISTS(SELECT 1 FROM target), EXISTS(SELECT 1 FROM changed)",
    )
    .bind(project)
    .bind(device)
    .fetch_one(conn)
    .await?;
    Ok(exists.then_some(changed))
}

pub(in crate::work::jobs) async fn unpin(
    conn: &mut PgConnection,
    project: ProjectId,
) -> Result<Option<DeviceId>, Error> {
    let old: Option<(DeviceId,)> = sqlx::query_as(
        "DELETE FROM jobs.project_machines WHERE project_id = $1 RETURNING device_id",
    )
    .bind(project)
    .fetch_optional(conn)
    .await?;
    Ok(old.map(|(device,)| device))
}

/// `false` for a machine that never asked for work.
pub(in crate::work::jobs) async fn set_excluded(
    conn: &mut PgConnection,
    device: DeviceId,
    excluded: bool,
) -> Result<bool, Error> {
    let done = sqlx::query("UPDATE jobs.machines SET excluded = $2 WHERE device_id = $1")
        .bind(device)
        .bind(excluded)
        .execute(conn)
        .await?;
    Ok(done.rows_affected() == 1)
}

/// An unchanged decision is written again only after 1 minute, so a machine that asks often
/// writes little.
pub(in crate::work::jobs) async fn save_decisions(
    conn: &mut PgConnection,
    (offer, machine): (&Offer, &str),
    decided: &[(JobId, Verdict)],
    now: DateTime<Utc>,
) -> Result<(), Error> {
    let jobs: Vec<JobId> = decided.iter().map(|(job, _)| *job).collect();
    let verdicts: Vec<&str> = decided
        .iter()
        .map(|(_, verdict)| verdict.as_str())
        .collect();
    sqlx::query(
        "INSERT INTO jobs.decisions AS old \
         (job_id, device_id, machine, at, verdict, free_memory_bytes, free_disk_bytes) \
         SELECT job, $2, $3, $4, verdict, $5, $6 FROM unnest($1::uuid[], $7::text[]) AS new (job, verdict) \
         ON CONFLICT (job_id, device_id) DO UPDATE SET machine = $3, at = $4, \
         verdict = excluded.verdict, free_memory_bytes = $5, free_disk_bytes = $6 \
         WHERE old.verdict <> excluded.verdict OR old.at <= $4 - interval '1 minute'",
    )
    .bind(jobs)
    .bind(offer.device)
    .bind(machine)
    .bind(now)
    .bind(stored(offer.memory_bytes)?)
    .bind(stored(offer.disk_bytes)?)
    .bind(verdicts)
    .execute(conn)
    .await?;
    Ok(())
}

type DecisionRow = (DeviceId, String, String, i64, i64, DateTime<Utc>);

pub(in crate::work::jobs) async fn decisions_of(
    conn: &mut PgConnection,
    job: JobId,
) -> Result<Vec<Decision>, Error> {
    let rows: Vec<DecisionRow> = sqlx::query_as(
        "SELECT device_id, machine, verdict, free_memory_bytes, free_disk_bytes, at \
         FROM jobs.decisions WHERE job_id = $1 ORDER BY at DESC, device_id",
    )
    .bind(job)
    .fetch_all(conn)
    .await?;
    rows.into_iter()
        .map(|(device, machine, verdict, memory, disk, at)| {
            Ok(Decision {
                device,
                machine,
                verdict: Verdict::from_stored(&verdict).ok_or(Error::Unreadable)?,
                memory_bytes: count(memory)?,
                disk_bytes: count(disk)?,
                at,
            })
        })
        .collect()
}
