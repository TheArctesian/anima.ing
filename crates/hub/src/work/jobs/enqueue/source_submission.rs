//! A signed-in build request of a project gets one durable job across retries: a source image
//! or a desktop build (R-809).
use super::{Asker, Error, Job, NewJob, Queue, ended, insert_queued, queued, store, validate};
use crate::work::jobs::{SourceSubmission, placement};
use chrono::{DateTime, Utc};
use daemon_core::wire::WorkType;
use sqlx::PgConnection;
use uuid::Uuid;

const DESKTOP_RELEASE: &str = "desktop_release";
/// The queued or running desktop builds that one project may have (K10 Section 6.1).
const MOST_OPEN_DESKTOP_BUILDS: i64 = 4;

/// Whether a submission with the request `request` exists, so that a replay does not ask GitHub
/// again.
///
/// # Errors
/// `Database`.
pub(crate) async fn submitted(queue: Queue<'_>, request: Uuid) -> Result<bool, Error> {
    let mut conn = queue.db.acquire().await?;
    store::checkout::submission_exists(&mut conn, request).await
}

pub(crate) async fn enqueue_source(
    queue: Queue<'_>,
    (wanted, source): (NewJob, SourceSubmission),
    asker: Asker,
    now: DateTime<Utc>,
) -> Result<Job, Error> {
    let wanted = wanted.bind_source_target()?;
    validate(&wanted)?;
    let desktop = wanted.parameters["recipe"] == DESKTOP_RELEASE;
    if source.request.is_nil()
        || wanted.work_type != WorkType::Build
        || !(desktop || wanted.parameters["recipe"] == "source_image_v1")
        || (desktop && !desktop_holds(&wanted))
        || source.checkout.is_some() != placement::needs_private_checkout(&wanted)
    {
        return Err(Error::Invalid("the source build submission is invalid"));
    }
    let mut tx = queue.db.begin().await?;
    let outcome = async {
        if let Some(held) = store::checkout::locked_submission(&mut tx, source.request).await? {
            if held.operator != asker.0.id
                || held.repository != source.repository
                || held.checkout()? != source.checkout
            {
                return Err(conflict());
            }
            let job = store::job_locked(&mut tx, held.job)
                .await?
                .ok_or(Error::Unreadable)?;
            return if job.asked == wanted {
                Ok(job)
            } else {
                Err(conflict())
            };
        }
        if source.replay {
            return Err(Error::Invalid(
                "the build request is no longer known; send a new one",
            ));
        }
        if desktop {
            admit_desktop(&mut tx, &wanted).await?;
        }
        let job = queued(wanted, now);
        let operator = asker.0.id;
        insert_queued(&mut tx, &job, asker, now).await?;
        store::checkout::insert_submission(&mut tx, (job.id, operator), source).await?;
        Ok(job)
    }
    .await;
    ended(tx, outcome).await
}

fn conflict() -> Error {
    Error::Invalid("the build request already belongs to another submission")
}

/// A desktop build of a public repository: the closed parameters of K10 Section 6.1 and no
/// secret.
fn desktop_holds(wanted: &NewJob) -> bool {
    wanted.secrets.is_empty()
        && wanted.project.is_some()
        && wanted.parameters["origin"] == "default_branch"
        && wanted.parameters["trigger"] == "operator"
        && wanted.parameters.as_object().is_some_and(|parameters| {
            daemon_core::work::types::build_holds(parameters, &[], wanted.kind)
        })
}

/// One desktop build of a commit and target at a time, and at most four of a project, under the
/// lock of the project row so that two requests cannot both pass.
async fn admit_desktop(conn: &mut PgConnection, wanted: &NewJob) -> Result<(), Error> {
    let project = wanted
        .project
        .ok_or(Error::Invalid("a desktop build names its project"))?;
    if !store::admin::lock_project(conn, project).await? {
        return Err(Error::Invalid("the project of the build no longer exists"));
    }
    let text = |member: &str| wanted.parameters[member].as_str().unwrap_or_default();
    let (open, same) =
        store::admin::open_desktop_builds(conn, project, (text("commit"), text("target"))).await?;
    if same {
        return Err(Error::Invalid(
            "a desktop build of this commit and target is already queued or running",
        ));
    }
    if open >= MOST_OPEN_DESKTOP_BUILDS {
        return Err(Error::Invalid(
            "the project already has four desktop builds queued or running",
        ));
    }
    Ok(())
}

/// An exact read in the caller's snapshot. A missing row cannot submit a new build.
pub(crate) async fn recover_source(
    conn: &mut PgConnection,
    operator: crate::ids::OperatorId,
    wanted: NewJob,
    source: &SourceSubmission,
) -> Result<Option<(crate::ids::JobId, super::State, u32)>, Error> {
    Ok(bound_source(conn, operator, wanted, source)
        .await?
        .map(|job| (job.id, job.state, job.attempt)))
}

/// Only the exact successful holder may cross the A2s boundary.
#[cfg(all(unix, debug_assertions, feature = "disposable-a2s"))]
pub(crate) async fn retained_holder(
    conn: &mut PgConnection,
    operator: crate::ids::OperatorId,
    (wanted, source): (NewJob, &SourceSubmission),
    expected: (crate::ids::JobId, u32),
) -> Result<Option<crate::ids::DeviceId>, Error> {
    Ok(bound_source(conn, operator, wanted, source)
        .await?
        .filter(|job| job.state == super::State::Done && (job.id, job.attempt) == expected)
        .and_then(|job| job.last_device))
}

async fn bound_source(
    conn: &mut PgConnection,
    operator: crate::ids::OperatorId,
    wanted: NewJob,
    source: &SourceSubmission,
) -> Result<Option<Job>, Error> {
    if source.checkout.is_some() == source.public_identity.is_some()
        || !source.replay
        || source.request.is_nil()
        || wanted.work_type != WorkType::Build
        || wanted.parameters["recipe"] != "source_image_v1"
    {
        return Ok(None);
    }
    let wanted = wanted.bind_source_target()?;
    Ok(store::requested_source(conn, operator, source)
        .await?
        .filter(|job| job.asked == wanted))
}
