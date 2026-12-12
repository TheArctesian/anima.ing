#![expect(
    clippy::unused_async_trait_impl,
    reason = "the async-graphql Enum derive generates async trait impls"
)]

mod route_requests;

use std::sync::Arc;

pub use self::route_requests::{RouteRequestMutation, RouteRequestQuery};

use async_graphql::{Context, Enum, ID, InputObject, Object, OneofObject, Result, SimpleObject};
use chrono::{DateTime, TimeDelta, Utc};

use super::{
    approval,
    recovery::{self, HostingApplyRecoveryInput, HostingApplyRecoveryPage},
    store::{self, CatalogueIntent, PrepareError, Principal, Request},
};
use crate::{
    api_errors::{ErrorCode, FieldError, coded, internal, invalid, pool, schema_dependency},
    clock::Clock,
    fleet::{
        access::{Authenticated, Identity, Scope, TokenKind, operator_only},
        credentials::Secret,
        devices,
    },
    ids::{DeviceId, JobId},
    work::{catalogue, jobs},
};

const LIFETIME: TimeDelta = TimeDelta::minutes(30);

#[derive(Default)]
pub struct Query;

#[derive(Default)]
pub struct Mutation;

#[derive(Clone, Copy, Eq, PartialEq, Enum)]
enum HostingAction {
    CatalogueInstall,
}

#[derive(Clone, Copy, Eq, PartialEq, Enum)]
enum HostingRequestState {
    PendingReview,
    Queued,
    Expired,
}

#[derive(Clone, Copy, Eq, PartialEq, Enum)]
enum HostingReviewBlocker {
    OperatorApprovalRequired,
    HostedApprovalUnavailable,
}

#[derive(SimpleObject)]
struct HostingCapability {
    action: HostingAction,
    can_prepare: bool,
    can_execute: bool,
    blocker: Option<HostingReviewBlocker>,
}

#[derive(InputObject)]
struct HostingCatalogueIntentInput {
    device_id: ID,
    entry_id: String,
    recipe_revision: String,
}

#[derive(OneofObject)]
enum HostingRequestInput {
    CatalogueInstall(HostingCatalogueIntentInput),
}

#[derive(InputObject)]
struct HostingApprovalInput {
    id: ID,
    revision: i32,
    recipe_revision: String,
    totp_code: String,
}

#[derive(SimpleObject)]
#[graphql(complex)]
struct HostingRequest {
    id: ID,
    action: HostingAction,
    revision: i32,
    expires_at: DateTime<Utc>,
    state: HostingRequestState,
    blocker: Option<HostingReviewBlocker>,
    review_path: String,
    device_id: ID,
    device_name: String,
    entry_id: String,
    entry_name: String,
    entry_version: String,
    recipe_revision: String,
    needs_open_to_network: bool,
    job_id: Option<ID>,
    application_id: Option<ID>,
}

#[async_graphql::ComplexObject]
impl HostingRequest {
    /// Observed queue state of the request's bound job, when it is still available.
    async fn job_state(&self, ctx: &Context<'_>) -> Result<Option<jobs::graphql::WorkJobState>> {
        let Some(id) = &self.job_id else {
            return Ok(None);
        };
        let job = jobs::application_apply(pool(ctx)?, id.parse::<JobId>().map_err(internal)?)
            .await
            .map_err(internal)?;
        Ok(job.map(|job| job.state.into()))
    }
}

#[Object(name = "HostingQuery")]
impl Query {
    /// Recover existing application operation IDs in this credential's scope.
    #[graphql(guard = "Authenticated")]
    async fn hosting_apply_recovery(
        &self,
        ctx: &Context<'_>,
        input: HostingApplyRecoveryInput,
    ) -> Result<HostingApplyRecoveryPage> {
        recovery::read(ctx, &input).await
    }

    /// The Hosting actions available to this credential.
    #[graphql(guard = "Authenticated")]
    #[expect(
        clippy::unused_async,
        clippy::unused_async_trait_impl,
        reason = "async-graphql resolvers must be async; this one can fail"
    )]
    async fn hosting_capabilities(&self, ctx: &Context<'_>) -> Result<Vec<HostingCapability>> {
        let identity = operator_only(ctx, "hostingCapabilities")?;
        let local = approval::self_hosted(ctx)?;
        Ok(vec![HostingCapability {
            action: HostingAction::CatalogueInstall,
            can_prepare: can_request(identity),
            can_execute: local
                && identity.is_person_in_browser()
                && identity.scope() == Scope::Write,
            blocker: Some(review_blocker(local)),
        }])
    }

    /// One request created by this principal, or null when it is absent.
    #[graphql(guard = "Authenticated")]
    async fn hosting_request(&self, ctx: &Context<'_>, id: ID) -> Result<Option<HostingRequest>> {
        let subject = principal(ctx, "hostingRequest")?;
        let id = id
            .parse()
            .map_err(|_| bad("id", "That request ID is invalid."))?;
        let row = store::request(pool(ctx)?, subject, id)
            .await
            .map_err(internal)?;
        let now = now(ctx)?;
        let local = approval::self_hosted(ctx)?;
        Ok(row.map(|row| view(row, now, local)))
    }

    /// Review one of this operator's requests from an independent browser session, never an API key.
    #[graphql(guard = "Authenticated")]
    async fn hosting_review(&self, ctx: &Context<'_>, id: ID) -> Result<Option<HostingRequest>> {
        let identity = approval::reviewer(ctx, "hostingReview")?;
        let operator = identity.operator().ok_or_else(|| {
            coded(
                "Open the request in a signed-in browser.",
                ErrorCode::Forbidden,
            )
        })?;
        let id = id
            .parse()
            .map_err(|_| bad("id", "That request ID is invalid."))?;
        let row = store::review(pool(ctx)?, operator.id, id)
            .await
            .map_err(internal)?;
        let now = now(ctx)?;
        let local = approval::self_hosted(ctx)?;
        Ok(row.map(|row| view(row, now, local)))
    }
}

#[Object(name = "HostingMutation")]
impl Mutation {
    /// Prepare an exact proposal for operator review.
    #[graphql(guard = "Authenticated")]
    async fn prepare_hosting_request(
        &self,
        ctx: &Context<'_>,
        input: HostingRequestInput,
    ) -> Result<HostingRequest> {
        let subject = principal(ctx, "prepareHostingRequest")?;
        let HostingRequestInput::CatalogueInstall(input) = input;
        let intent = catalogue_intent(ctx, input).await?;
        let now = now(ctx)?;
        let row = store::prepare(pool(ctx)?, subject, intent, (now, now + LIFETIME))
            .await
            .map_err(|error| match error {
                PrepareError::Quota => {
                    coded("Too many pending Hosting requests.", ErrorCode::Conflict)
                }
                error @ PrepareError::Database(_) => internal(error),
            })?;
        Ok(view(row, now, approval::self_hosted(ctx)?))
    }

    /// Approve the reviewed revision using a fresh authenticator code in a self-hosted browser, never an API key.
    #[graphql(guard = "Authenticated")]
    async fn approve_hosting_request(
        &self,
        ctx: &Context<'_>,
        input: HostingApprovalInput,
    ) -> Result<HostingRequest> {
        let row = approval::approve(
            ctx,
            input.id,
            (input.revision, &input.recipe_revision),
            Secret::from(input.totp_code),
        )
        .await?;
        Ok(view(row, now(ctx)?, true))
    }
}

fn now(ctx: &Context<'_>) -> Result<DateTime<Utc>> {
    Ok(schema_dependency::<Arc<dyn Clock>>(ctx)?.now())
}

fn principal(ctx: &Context<'_>, root: &str) -> Result<Principal> {
    let identity = operator_only(ctx, root)?;
    let operator = identity
        .operator()
        .filter(|_| can_request(identity))
        .ok_or_else(|| {
            coded(
                "This credential cannot use Hosting requests.",
                ErrorCode::Forbidden,
            )
        })?;
    Ok(Principal {
        operator: operator.id,
        requester: identity.hosting_requester(),
    })
}

fn can_request(identity: &Identity) -> bool {
    identity.scope() == Scope::Write
        && matches!(
            identity.kind(),
            TokenKind::ApiKey | TokenKind::Login | TokenKind::CommandLine
        )
}

async fn catalogue_intent(
    ctx: &Context<'_>,
    input: HostingCatalogueIntentInput,
) -> Result<CatalogueIntent> {
    let device_id = input
        .device_id
        .parse::<DeviceId>()
        .map_err(|_| bad("deviceId", "That device ID is invalid."))?;
    let recipe = catalogue::entry(&input.entry_id)
        .ok_or_else(|| coded("That catalogue entry is unavailable.", ErrorCode::NotFound))?;
    if recipe.revision != input.recipe_revision {
        return Err(coded(
            "The recipe changed. Read the catalogue entry again.",
            ErrorCode::Conflict,
        ));
    }
    let install = catalogue::install(Some(recipe), catalogue::Ask::default());
    if let Some(refusal) = install.refusal {
        return Err(coded(refusal.reason(), ErrorCode::Conflict));
    }
    let device = devices::get(pool(ctx)?, device_id)
        .await
        .map_err(|error| match error {
            devices::Error::NotFound(_) => {
                coded("That machine is unavailable.", ErrorCode::NotFound)
            }
            other => internal(other),
        })?;
    Ok(CatalogueIntent {
        device_id,
        device_name: device.name,
        device_revision: device.updated_at,
        entry_id: input.entry_id,
        entry_name: recipe.entry.name.clone(),
        entry_version: recipe.entry.version.clone(),
        recipe_revision: recipe.revision.clone(),
        needs_open_to_network: install.needs_open_to_network,
    })
}

fn review_blocker(local: bool) -> HostingReviewBlocker {
    if local {
        HostingReviewBlocker::OperatorApprovalRequired
    } else {
        HostingReviewBlocker::HostedApprovalUnavailable
    }
}

fn view(row: Request, now: DateTime<Utc>, local: bool) -> HostingRequest {
    let state = if row.queued_job_id.is_some() {
        HostingRequestState::Queued
    } else if row.expires_at <= now {
        HostingRequestState::Expired
    } else {
        HostingRequestState::PendingReview
    };
    HostingRequest {
        id: ID(row.id.to_string()),
        action: HostingAction::CatalogueInstall,
        revision: row.revision,
        expires_at: row.expires_at,
        state,
        blocker: (state == HostingRequestState::PendingReview).then(|| review_blocker(local)),
        review_path: format!("/hosting/requests/{}", row.id),
        device_id: ID(row.intent.0.device_id.to_string()),
        device_name: row.intent.0.device_name,
        entry_id: row.intent.0.entry_id,
        entry_name: row.intent.0.entry_name,
        entry_version: row.intent.0.entry_version,
        recipe_revision: row.intent.0.recipe_revision,
        needs_open_to_network: row.intent.0.needs_open_to_network,
        job_id: row.queued_job_id.map(|id| ID(id.to_string())),
        application_id: row.application_id.map(|id| ID(id.to_string())),
    }
}

fn bad(field: &'static str, message: &'static str) -> async_graphql::Error {
    invalid(&[FieldError::new(field, message)])
}
