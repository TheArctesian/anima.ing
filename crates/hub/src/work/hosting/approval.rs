use std::sync::Arc;

use async_graphql::{Context, ID, Result};
use chrono::{DateTime, TimeDelta, Utc};
use serde_json::json;
use sqlx::PgConnection;
use uuid::Uuid;

use super::store::{self, CatalogueIntent, Request};
use crate::{
    api_errors::{ErrorCode, coded, internal, pool, schema_dependency},
    clock::Clock,
    config::Config,
    fleet::{
        access::{
            Identity, Recheck, SameOrigin, Scope, fresh_hosting_totp, lock_factor_account,
            lock_hosting_browser, operator_only,
        },
        credentials::{Secret, Vault},
        devices,
        events::{self, AuditAction, AuditTarget, Bus, ClientAddr, NewAudit},
    },
    work::{catalogue, jobs},
};

pub(super) fn reviewer<'a>(ctx: &Context<'a>, root: &str) -> Result<&'a Identity> {
    let identity = operator_only(ctx, root)?;
    if identity.is_person_in_browser() && identity.scope() == Scope::Write {
        Ok(identity)
    } else {
        Err(coded(
            "Open the request in a signed-in browser.",
            ErrorCode::Forbidden,
        ))
    }
}

pub(super) fn self_hosted(ctx: &Context<'_>) -> Result<bool> {
    Ok(schema_dependency::<Arc<Config>>(ctx)?
        .hosted_cloud_key_file
        .is_none())
}

pub(super) async fn approve(
    ctx: &Context<'_>,
    id: ID,
    (revision, recipe_revision): (i32, &str),
    code: Secret,
) -> Result<Request> {
    let reviewer = reviewer(ctx, "approveHostingRequest")?;
    if ctx.data_opt::<SameOrigin>().is_none() {
        return Err(coded(
            "Submit approval from this hub's browser page.",
            ErrorCode::Forbidden,
        ));
    }
    if !self_hosted(ctx)? {
        return Err(coded(
            "Hosted approvals are unavailable.",
            ErrorCode::Forbidden,
        ));
    }
    let id = id.parse::<Uuid>().map_err(|_| unavailable())?;
    let clock = schema_dependency::<Arc<dyn Clock>>(ctx)?;
    let mut tx = pool(ctx)?.begin().await.map_err(internal)?;
    let (request, session_expires) = lock_approval(&mut tx, reviewer, id).await?;
    let now = clock.now();
    if session_expires <= now {
        return Err(unavailable());
    }
    if request.revision != revision || request.intent.recipe_revision != recipe_revision {
        return Err(coded(
            "The request changed. Open it again.",
            ErrorCode::Conflict,
        ));
    }
    if request.queued_job_id.is_some() {
        tx.commit().await.map_err(internal)?;
        return Ok(request);
    }
    if request.expires_at <= now {
        return Err(coded("This request expired.", ErrorCode::Conflict));
    }

    let code_text = std::str::from_utf8(code.expose()).map_err(internal)?;
    let vault = schema_dependency::<Vault>(ctx)?;
    let bus = schema_dependency::<Bus>(ctx)?;
    let verified = fresh_hosting_totp(&mut tx, (vault, bus), reviewer, (code_text, now))
        .await
        .map_err(internal)?;
    if verified != Recheck::Passed {
        tx.commit().await.map_err(internal)?;
        return Err(factor_refusal(verified));
    }
    let deadline = request
        .expires_at
        .min(session_expires)
        .min(now + TimeDelta::seconds(30));
    let result = queue(ctx, &mut tx, (reviewer, now), request).await?;
    if clock.now() >= deadline {
        return Err(coded(
            "The approval expired during the submission.",
            ErrorCode::Conflict,
        ));
    }
    tx.commit().await.map_err(internal)?;
    Ok(result)
}

async fn lock_approval(
    conn: &mut PgConnection,
    reviewer: &Identity,
    id: Uuid,
) -> Result<(Request, DateTime<Utc>)> {
    let operator = reviewer.operator().ok_or_else(unavailable)?;
    if !lock_factor_account(conn, operator.id)
        .await
        .map_err(internal)?
    {
        return Err(unavailable());
    }
    let (request, requester_expires) = store::lock_review(conn, operator.id, id)
        .await
        .map_err(internal)?
        .ok_or_else(unavailable)?;
    let reviewer_expires = lock_hosting_browser(conn, reviewer)
        .await
        .map_err(internal)?
        .ok_or_else(|| factor_refusal(Recheck::SignedOut))?;
    Ok((
        request,
        reviewer_expires.min(requester_expires.unwrap_or(reviewer_expires)),
    ))
}

async fn queue(
    ctx: &Context<'_>,
    conn: &mut PgConnection,
    (reviewer, now): (&Identity, DateTime<Utc>),
    request: Request,
) -> Result<Request> {
    let intent = &request.intent;
    let (entry, files) = reviewed_files(conn, intent).await?;
    let vault = schema_dependency::<Vault>(ctx)?;
    let operator = reviewer.operator().ok_or_else(unavailable)?.clone();
    let client = *schema_dependency::<ClientAddr>(ctx)?;
    let application = Uuid::now_v7();
    let ready = jobs::prepare_application_apply(
        vault,
        (application, intent.device_id, true, true),
        files,
        now,
    )
    .await
    .map_err(queue_error)?;
    let job = ready
        .enqueue_in(conn, (operator.clone(), client), now)
        .await
        .map_err(queue_error)?;
    let installed = catalogue::Installed::of(entry, None, (application, intent.device_id), now);
    catalogue::record_install(conn, &installed)
        .await
        .map_err(internal)?;
    let receipt = store::queued(
        conn,
        request.id,
        (reviewer.hosting_requester(), now),
        (job.id, application),
    )
    .await
    .map_err(internal)?;
    events::audit(
        conn,
        now,
        NewAudit {
            operator,
            action: AuditAction::Accept,
            target: AuditTarget::Job(job.id),
            client,
            change: json!({ "hostingRequestId": request.id, "revision": request.revision }),
        },
    )
    .await
    .map_err(internal)?;
    Ok(receipt)
}

/// The entry of the request and the files of its install.
async fn reviewed_files(
    conn: &mut PgConnection,
    intent: &CatalogueIntent,
) -> Result<(&'static catalogue::Listed, jobs::ApplicationFiles)> {
    let device_revision = devices::lock_hosting_revision(conn, intent.device_id)
        .await
        .map_err(|error| match error {
            devices::Error::NotFound(_) => {
                coded("The target machine is unavailable.", ErrorCode::Conflict)
            }
            other => internal(other),
        })?;
    if device_revision != intent.device_revision {
        return Err(coded(
            "The target machine changed. Prepare the request again.",
            ErrorCode::Conflict,
        ));
    }
    let entry = catalogue::entry(&intent.entry_id)
        .filter(|entry| entry.revision == intent.recipe_revision)
        .ok_or_else(|| coded("The catalogue recipe changed.", ErrorCode::Conflict))?;
    // Only the existing tested application install path participates in this executor.
    let install = catalogue::install(Some(entry), catalogue::Ask::default());
    if let Some(refusal) = install.refusal {
        return Err(coded(refusal.reason(), ErrorCode::Conflict));
    }
    // The person reviewed this request with `compose.yaml`; the GPU form of task H281 is for
    // `installCatalogueEntry` only.
    let (compose, environment) = catalogue::files_of(entry, None).map_err(internal)?;
    let files = jobs::ApplicationFiles {
        compose: Secret::from(compose),
        environment: Some(Secret::from(environment)),
    };
    Ok((entry, files))
}

fn unavailable() -> async_graphql::Error {
    coded("That Hosting request is unavailable.", ErrorCode::NotFound)
}

pub(super) fn factor_refusal(outcome: Recheck) -> async_graphql::Error {
    let text = match outcome {
        Recheck::CodeRequired | Recheck::Passed => "Enter a fresh, unused authenticator code.",
        Recheck::NotEnrolled => "Set up an authenticator before approving Hosting requests.",
        Recheck::SignedOut => "Sign in to the browser again before approving this request.",
    };
    coded(text, ErrorCode::Forbidden)
}

fn queue_error(error: jobs::Error) -> async_graphql::Error {
    match error {
        jobs::Error::Invalid(message) => coded(message, ErrorCode::Conflict),
        other => internal(other),
    }
}
