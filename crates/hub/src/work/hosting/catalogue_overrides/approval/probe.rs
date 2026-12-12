use async_graphql::{Context, Result};
use chrono::{DateTime, Utc};
use daemon_core::wire::{AdmissionPort, ApplicationAdmission};

use super::{CatalogueOverrideReviewInput, Review, audit, present, unavailable};
use crate::{
    api_errors::{ErrorCode, coded, internal, pool},
    work::{
        hosting::catalogue_overrides::{
            store::checks,
            view::{self, CatalogueOverrideRequest},
        },
        jobs::catalogue_overrides as work,
    },
};

pub(in crate::work::hosting::catalogue_overrides) async fn probe(
    ctx: &Context<'_>,
    input: CatalogueOverrideReviewInput,
) -> Result<CatalogueOverrideRequest> {
    let db = pool(ctx)?;
    let mut review = Review::lock(
        ctx,
        "checkCatalogueOverrideAdmission",
        (input.id, input.revision),
    )
    .await?;
    if review.request.queued_job_id.is_some() {
        review.tx.commit().await.map_err(internal)?;
        return present(db, review.request, review.clock.now()).await;
    }
    let (_, compiled) = review.exact().await?;
    // All review enqueues take the exact device first, then the Hub-wide rate lock.
    sqlx::query("select pg_advisory_xact_lock(1127, 1)")
        .execute(&mut *review.tx)
        .await
        .map_err(internal)?;
    let now = review.clock.now();
    if now >= review.deadline {
        return Err(unavailable());
    }
    if !work::recent_offer(&mut review.tx, review.request.intent.device_id, now)
        .await
        .map_err(internal)?
    {
        return Ok(view::unsupported(review.request, now));
    }
    let sequence = match checks::limit(&mut review.tx, &review.request, now)
        .await
        .map_err(internal)?
    {
        checks::Enqueue::Existing => {
            review.tx.commit().await.map_err(internal)?;
            return present(db, review.request, now).await;
        }
        checks::Enqueue::Throttled => {
            return Err(coded(
                "Wait before asking for another admission check.",
                ErrorCode::Conflict,
            ));
        }
        checks::Enqueue::Next(sequence) => sequence,
    };
    enqueue(ctx, &mut review, (compiled, sequence), now).await?;
    if review.clock.now() >= review.deadline {
        return Err(unavailable());
    }
    review.tx.commit().await.map_err(internal)?;
    present(db, review.request, review.clock.now()).await
}

async fn enqueue(
    ctx: &Context<'_>,
    review: &mut Review<'_>,
    (compiled, sequence): (::catalogue::overrides::Compiled, i16),
    now: DateTime<Utc>,
) -> Result<()> {
    let parameters = ApplicationAdmission {
        version: 1,
        request_id: review.request.id,
        request_revision: review.request.revision,
        plan_digest: review.request.intent.digest.clone(),
        application: review.request.application_id,
        ports: compiled
            .ports
            .into_iter()
            .map(|port| AdmissionPort {
                service: port.service,
                target_port: port.target,
                published_port: port.published,
            })
            .collect(),
    };
    let job = work::enqueue_probe(
        &mut review.tx,
        review.request.intent.device_id,
        &parameters,
        now,
    )
    .await
    .map_err(internal)?;
    checks::add(
        &mut review.tx,
        &review.request,
        (sequence, job.id),
        (now, review.deadline),
    )
    .await
    .map_err(internal)?;
    audit(
        ctx,
        (&mut review.tx, review.reviewer),
        (&review.request, job.id),
        ("checking", now),
    )
    .await
}
