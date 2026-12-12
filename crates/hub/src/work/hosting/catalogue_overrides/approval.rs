use std::sync::Arc;

use async_graphql::{Context, ID, InputObject, Result};
use catalogue::overrides::Compiled;
use chrono::{DateTime, TimeDelta, Utc};
use daemon_core::wire::{AdmissionPort, ApplicationAdmission, CatalogueOverrideApply};
use serde_json::json;
use sqlx::{PgConnection, PgPool, Postgres, Transaction};
use uuid::Uuid;

use super::{
    plan,
    store::{self, Locked, Request, checks},
    view::{self, CatalogueOverrideRequest},
};
use crate::{
    api_errors::{ErrorCode, coded, internal, pool, schema_dependency},
    clock::Clock,
    fleet::{
        access::{
            Identity, Recheck, SameOrigin, fresh_hosting_totp, lock_factor_account,
            lock_hosting_browser,
        },
        credentials::{Secret, Vault},
        devices,
        events::{self, AuditAction, AuditTarget, Bus, ClientAddr, NewAudit},
    },
    ids::JobId,
    work::{
        catalogue::{self, Listed},
        hosting::approval as browser,
        jobs::{ApplicationFiles, catalogue_overrides as work},
    },
};

#[derive(InputObject)]
pub(super) struct CatalogueOverrideReviewInput {
    id: ID,
    revision: i32,
}

#[derive(InputObject)]
pub(super) struct CatalogueOverrideApprovalInput {
    id: ID,
    revision: i32,
    plan_digest: String,
    totp_code: String,
}

struct Review<'a> {
    tx: Transaction<'a, Postgres>,
    reviewer: &'a Identity,
    request: Request,
    clock: &'a dyn Clock,
    deadline: DateTime<Utc>,
}

impl<'a> Review<'a> {
    async fn lock(ctx: &Context<'a>, root: &str, (id, revision): (ID, i32)) -> Result<Self> {
        let reviewer = browser::reviewer(ctx, root)?;
        if ctx.data_opt::<SameOrigin>().is_none() || !browser::self_hosted(ctx)? {
            return Err(coded(
                "Open review from the signed-in self-hosted browser.",
                ErrorCode::Forbidden,
            ));
        }
        let operator = reviewer.operator().ok_or_else(unavailable)?;
        let id = id.parse::<Uuid>().map_err(|_| unavailable())?;
        let mut tx = pool(ctx)?.begin().await.map_err(internal)?;
        if !lock_factor_account(&mut tx, operator.id)
            .await
            .map_err(internal)?
        {
            return Err(unavailable());
        }
        let Locked {
            request,
            requester_expires,
        } = store::lock(&mut tx, operator.id, reviewer.hosting_requester(), id)
            .await
            .map_err(internal)?
            .ok_or_else(unavailable)?;
        let browser_expires = lock_hosting_browser(&mut tx, reviewer)
            .await
            .map_err(internal)?
            .ok_or_else(unavailable)?;
        let clock = schema_dependency::<Arc<dyn Clock>>(ctx)?.as_ref();
        let deadline = requester_expires.map_or(browser_expires, |at| at.min(browser_expires));
        if clock.now() >= deadline || request.revision != revision {
            return Err(unavailable());
        }
        Ok(Self {
            tx,
            reviewer,
            request,
            clock,
            deadline,
        })
    }

    async fn exact(&mut self) -> Result<(&'static Listed, Compiled)> {
        let intent = &self.request.intent.0;
        let machine = devices::lock_hosting_revision(&mut self.tx, intent.device_id)
            .await
            .map_err(|error| match error {
                devices::Error::NotFound(_) => unavailable(),
                other => internal(other),
            })?;
        if machine != intent.device_revision {
            return Err(coded(
                "The target machine changed. Open a new plan.",
                ErrorCode::Conflict,
            ));
        }
        let recipe = plan::exact(&intent.entry_id, &intent.recipe_revision)?;
        let derived = plan::derivative(recipe, &intent.changes)?;
        if plan::digest(recipe, intent.device_id, machine, &derived)? != intent.digest {
            return Err(coded(
                "The recipe changed. Open a new plan.",
                ErrorCode::Conflict,
            ));
        }
        self.deadline = self.deadline.min(self.request.expires_at);
        if self.clock.now() >= self.deadline {
            return Err(unavailable());
        }
        Ok((recipe, derived))
    }
}

pub(super) async fn probe<'a>(
    ctx: &Context<'a>,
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
        &mut review.tx,
        review.reviewer,
        (&review.request, job.id),
        ("checking", now),
    )
    .await?;
    if review.clock.now() >= review.deadline {
        return Err(unavailable());
    }
    review.tx.commit().await.map_err(internal)?;
    present(db, review.request, review.clock.now()).await
}

pub(super) async fn approve<'a>(
    ctx: &Context<'a>,
    input: CatalogueOverrideApprovalInput,
) -> Result<CatalogueOverrideRequest> {
    let db = pool(ctx)?;
    let mut review =
        Review::lock(ctx, "approveCatalogueOverride", (input.id, input.revision)).await?;
    if input.plan_digest != review.request.intent.digest {
        return Err(coded("The reviewed plan changed.", ErrorCode::Conflict));
    }
    if review.request.queued_job_id.is_some() {
        if review.request.approved_by != Some(review.reviewer.hosting_requester()) {
            return Err(unavailable());
        }
        review.tx.commit().await.map_err(internal)?;
        return present(db, review.request, review.clock.now()).await;
    }
    let (recipe, compiled) = review.exact().await?;
    let check = checks::passing(&mut review.tx, review.request.id, review.clock.now())
        .await
        .map_err(internal)?
        .ok_or_else(needs_admission)?;
    let now = review.clock.now();
    let deadline = review
        .deadline
        .min(check.valid_until.ok_or_else(needs_admission)?)
        .min(now + TimeDelta::seconds(30));
    if now >= deadline {
        return Err(needs_admission());
    }
    let vault = schema_dependency::<Vault>(ctx)?;
    let bus = schema_dependency::<Bus>(ctx)?;
    let code = Secret::from(input.totp_code);
    let code = std::str::from_utf8(code.expose()).map_err(internal)?;
    let verified = fresh_hosting_totp(&mut review.tx, (vault, bus), review.reviewer, (code, now))
        .await
        .map_err(internal)?;
    if verified != Recheck::Passed {
        review.tx.commit().await.map_err(internal)?;
        return Err(browser::factor_refusal(verified));
    }
    let apply = apply_parameters(
        &review.request,
        check.admission_id.ok_or_else(needs_admission)?,
    );
    let files = catalogue::filled_environment(&compiled.environment, &recipe.entry.anima.generated)
        .map_err(internal)?;
    let files = ApplicationFiles {
        compose: Secret::from(compiled.compose),
        environment: Some(Secret::from(files)),
    };
    let job = work::enqueue_apply(
        &mut review.tx,
        vault,
        (review.request.intent.device_id, apply),
        files,
        now,
    )
    .await
    .map_err(internal)?;
    let receipt = store::bind_apply(
        &mut review.tx,
        review.request.id,
        (check.job_id, job.id),
        (review.reviewer.hosting_requester(), now),
    )
    .await
    .map_err(internal)?;
    audit(
        ctx,
        &mut review.tx,
        review.reviewer,
        (&receipt, job.id),
        ("queued", now),
    )
    .await?;
    if review.clock.now() >= deadline {
        return Err(needs_admission());
    }
    review.tx.commit().await.map_err(internal)?;
    present(db, receipt, review.clock.now()).await
}

fn apply_parameters(request: &Request, admission_id: Uuid) -> CatalogueOverrideApply {
    CatalogueOverrideApply {
        version: 1,
        request_id: request.id,
        request_revision: request.revision,
        plan_digest: request.intent.digest.clone(),
        application: request.application_id,
        admission_id,
        file_sha256: String::new(),
        environment_sha256: None,
        pull: true,
        keep: 1,
    }
}

async fn audit(
    ctx: &Context<'_>,
    conn: &mut PgConnection,
    reviewer: &Identity,
    (request, job): (&Request, JobId),
    (outcome, now): (&str, DateTime<Utc>),
) -> Result<()> {
    events::audit(
        conn,
        now,
        NewAudit {
            operator: reviewer.operator().ok_or_else(unavailable)?.clone(),
            action: AuditAction::Accept,
            target: AuditTarget::Job(job),
            client: *schema_dependency::<ClientAddr>(ctx)?,
            change: json!({
                "catalogueOverrideRequestId": request.id,
                "deviceId": request.intent.device_id,
                "revision": request.revision,
                "digest": request.intent.digest,
                "outcome": outcome,
            }),
        },
    )
    .await
    .map_err(internal)
}

async fn present(
    db: &PgPool,
    request: Request,
    now: DateTime<Utc>,
) -> Result<CatalogueOverrideRequest> {
    view::from_request(db, request, now, true, true).await
}

fn unavailable() -> async_graphql::Error {
    coded(
        "That Catalogue override review is unavailable.",
        ErrorCode::Conflict,
    )
}

fn needs_admission() -> async_graphql::Error {
    coded(
        "Run a fresh passing machine admission check before approving.",
        ErrorCode::Conflict,
    )
}
