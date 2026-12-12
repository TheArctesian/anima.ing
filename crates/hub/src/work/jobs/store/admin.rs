use chrono::{DateTime, Utc};
use sqlx::PgConnection;

use super::{JobRow, SELECT_JOB};
use crate::{
    ids::{DeviceId, JobId, ProjectId},
    work::jobs::{Error, Job},
};

// These jobs have their own exact, scoped receipt and browser review.
const PUBLIC_WORK: &str = "work_type NOT IN ('application_admission', 'catalogue_override_apply')";

pub(in crate::work::jobs) async fn public_job(
    conn: &mut PgConnection,
    id: JobId,
) -> Result<Option<Job>, Error> {
    let sql = format!("{SELECT_JOB} WHERE id = $1 AND {PUBLIC_WORK} FOR UPDATE");
    let row: Option<JobRow> = sqlx::query_as(&sql).bind(id).fetch_optional(conn).await?;
    row.map(Job::try_from).transpose()
}

pub(in crate::work::jobs) async fn page(
    conn: &mut PgConnection,
    limit: i64,
    after: Option<(DateTime<Utc>, JobId)>,
    (state, project): (Option<&str>, Option<ProjectId>),
) -> Result<Vec<Job>, Error> {
    let (time, id) = after.unzip();
    let rows: Vec<JobRow> = sqlx::query_as(&format!(
        "{SELECT_JOB} WHERE ($1::timestamptz IS NULL OR (created_at, id) < ($1, $2))
         AND ($3::text IS NULL OR state = $3)
         AND ($5::uuid IS NULL OR project_id = $5)
         AND {PUBLIC_WORK}
         ORDER BY created_at DESC, id DESC LIMIT $4",
    ))
    .bind(time)
    .bind(id)
    .bind(state)
    .bind(limit)
    .bind(project)
    .fetch_all(conn)
    .await?;
    rows.into_iter().map(Job::try_from).collect()
}

/// How many `desktop_release` builds of `project` are queued or running, and whether one of
/// them is of `commit` and `target` (R-809).
pub(in crate::work::jobs) async fn open_desktop_builds(
    conn: &mut PgConnection,
    project: ProjectId,
    (commit, target): (&str, &str),
) -> Result<(i64, bool), Error> {
    Ok(sqlx::query_as(
        "SELECT count(*), COALESCE(bool_or(parameters->>'commit' = $2 AND parameters->>'target' = $3), false)
         FROM jobs.jobs WHERE project_id = $1 AND work_type = 'build'
         AND parameters->>'recipe' = 'desktop_release' AND state NOT IN ('done', 'failed', 'stopped')",
    )
    .bind(project)
    .bind(commit)
    .bind(target)
    .fetch_one(conn)
    .await?)
}

pub(in crate::work::jobs) async fn lock_project(
    conn: &mut PgConnection,
    project: ProjectId,
) -> Result<bool, Error> {
    let found: Option<ProjectId> =
        sqlx::query_scalar("SELECT id FROM projects.projects WHERE id = $1 FOR UPDATE")
            .bind(project)
            .fetch_optional(conn)
            .await?;
    Ok(found.is_some())
}

pub(in crate::work::jobs) async fn replace_devices(
    conn: &mut PgConnection,
    project: ProjectId,
    devices: &[DeviceId],
) -> Result<(), Error> {
    sqlx::query("DELETE FROM jobs.project_devices WHERE project_id = $1")
        .bind(project)
        .execute(&mut *conn)
        .await?;
    sqlx::query(
        "INSERT INTO jobs.project_devices (project_id, device_id)
         SELECT $1, device FROM unnest($2::uuid[]) AS offered(device)",
    )
    .bind(project)
    .bind(devices)
    .execute(conn)
    .await?;
    Ok(())
}
