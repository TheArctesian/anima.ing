//! The exact immutable Catalogue proposal and the separately authorized browser edge (H75).

mod approval;
mod plan;
mod store;
mod view;

use async_graphql::{Context, ID, InputObject, Object, Result};
use uuid::{Uuid, Version};

use self::{
    approval::{CatalogueOverrideApprovalInput, CatalogueOverrideReviewInput},
    plan::{Proposal, plan},
    store::{PrepareError, Request},
    view::CatalogueOverrideRequest,
};
use super::{approval as browser, graphql::now, store::Principal};
use crate::{
    api_errors::{ErrorCode, coded, internal, pool, schema_dependency},
    fleet::access::{Authenticated, Permission, SameOrigin, Scope, TokenKind, operator_only},
    work::catalogue::overrides::{CatalogueOverridePlan, CatalogueOverrideProposalInput},
};

#[derive(Default)]
pub struct Query;

#[derive(Default)]
pub struct Mutation;

#[derive(InputObject)]
struct CatalogueOverridePreparationInput {
    idempotency_key: ID,
    proposal: CatalogueOverrideProposalInput,
    plan_digest: String,
}

#[Object(name = "CatalogueOverrideQuery")]
impl Query {
    /// Plan an exact reviewed Catalogue override without requesting machine work.
    #[graphql(guard = "Authenticated")]
    async fn catalogue_override_plan(
        &self,
        ctx: &Context<'_>,
        input: CatalogueOverrideProposalInput,
    ) -> Result<CatalogueOverridePlan> {
        principal(ctx, "catalogueOverridePlan")?;
        Ok(plan(ctx, Proposal::try_from(input)?).await?.projection)
    }

    /// Read the precise Catalogue override prepared by this credential.
    #[graphql(guard = "Authenticated")]
    async fn catalogue_override_request(
        &self,
        ctx: &Context<'_>,
        id: ID,
    ) -> Result<Option<CatalogueOverrideRequest>> {
        let requester = principal(ctx, "catalogueOverrideRequest")?;
        let Some(id) = id.parse::<Uuid>().ok() else {
            return Ok(None);
        };
        let row = store::read(
            pool(ctx)?,
            requester.operator,
            Some(requester.requester),
            id,
        )
        .await
        .map_err(internal)?;
        if let Some(request) = row {
            Ok(Some(present(ctx, request, false).await?))
        } else {
            Ok(None)
        }
    }

    /// Review one of this operator's Catalogue overrides in a signed-in browser, never an API key.
    #[graphql(guard = "Authenticated")]
    async fn catalogue_override_review(
        &self,
        ctx: &Context<'_>,
        id: ID,
    ) -> Result<Option<CatalogueOverrideRequest>> {
        let reviewer = browser::reviewer(ctx, "catalogueOverrideReview")?;
        let Some(operator) = reviewer.operator() else {
            return Ok(None);
        };
        let Some(id) = id.parse::<Uuid>().ok() else {
            return Ok(None);
        };
        let row = store::read(pool(ctx)?, operator.id, None, id)
            .await
            .map_err(internal)?;
        if let Some(request) = row {
            Ok(Some(present(ctx, request, true).await?))
        } else {
            Ok(None)
        }
    }
}

#[Object(name = "CatalogueOverrideMutation")]
impl Mutation {
    /// Request one bounded machine admission check from the review browser, never an API key.
    #[graphql(guard = "Authenticated")]
    async fn check_catalogue_override_admission(
        &self,
        ctx: &Context<'_>,
        input: CatalogueOverrideReviewInput,
    ) -> Result<CatalogueOverrideRequest> {
        approval::probe(ctx, input).await
    }

    /// Approve the exact checked plan with a fresh browser authenticator code, never an API key.
    #[graphql(guard = "Authenticated")]
    async fn approve_catalogue_override(
        &self,
        ctx: &Context<'_>,
        input: CatalogueOverrideApprovalInput,
    ) -> Result<CatalogueOverrideRequest> {
        approval::approve(ctx, input).await
    }

    /// Prepare one inert exact Catalogue override request for a separate browser review.
    #[graphql(guard = "Authenticated")]
    async fn prepare_catalogue_override(
        &self,
        ctx: &Context<'_>,
        input: CatalogueOverridePreparationInput,
    ) -> Result<CatalogueOverrideRequest> {
        let requester = principal(ctx, "prepareCatalogueOverride")?;
        let identity = operator_only(ctx, "prepareCatalogueOverride")?;
        if identity.kind() == TokenKind::Browser && ctx.data_opt::<SameOrigin>().is_none() {
            return Err(coded(
                "Prepare this request from its signed-in browser.",
                ErrorCode::Forbidden,
            ));
        }
        let idempotency_key = input
            .idempotency_key
            .parse::<Uuid>()
            .ok()
            .filter(|id| id.get_version() == Some(Version::Random))
            .ok_or_else(|| {
                coded(
                    "A random UUID idempotency key is required.",
                    ErrorCode::Validation,
                )
            })?;
        let proposal = Proposal::try_from(input.proposal)?;
        let digest = proposal.idempotency_digest(&input.plan_digest)?;
        let db = pool(ctx)?;
        if let Some(existing) = store::by_key(db, &requester, idempotency_key)
            .await
            .map_err(internal)?
        {
            return present(ctx, existing.replay(&digest).map_err(prepare_error)?, false).await;
        }
        let planned = plan(ctx, proposal).await?;
        if planned.intent.digest != input.plan_digest {
            return Err(coded(
                "That Catalogue override plan changed.",
                ErrorCode::Conflict,
            ));
        }
        let request = store::prepare(
            (
                db,
                schema_dependency::<std::sync::Arc<dyn crate::clock::Clock>>(ctx)?.as_ref(),
            ),
            &requester,
            (idempotency_key, digest),
            planned,
        )
        .await
        .map_err(prepare_error)?;
        present(ctx, request, false).await
    }
}

async fn present(
    ctx: &Context<'_>,
    request: Request,
    reviewer: bool,
) -> Result<CatalogueOverrideRequest> {
    view::from_request(
        pool(ctx)?,
        request,
        now(ctx)?,
        (browser::self_hosted(ctx)?, reviewer),
    )
    .await
}

fn principal(ctx: &Context<'_>, root: &str) -> Result<Principal> {
    let identity = operator_only(ctx, root)?;
    let authority = identity.scope() == Scope::Write
        && match identity.kind() {
            TokenKind::ApiKey => identity
                .permissions()
                .contains(&Permission::CatalogueOverrideRequest),
            TokenKind::Login | TokenKind::CommandLine => true,
            TokenKind::Browser => identity.is_person_in_browser(),
            TokenKind::Builder => false,
        };
    let operator = identity.operator().filter(|_| authority).ok_or_else(|| {
        coded(
            "This credential cannot use Catalogue overrides.",
            ErrorCode::Forbidden,
        )
    })?;
    Ok(Principal {
        operator: operator.id,
        requester: identity.hosting_requester(),
    })
}

fn prepare_error(error: PrepareError) -> async_graphql::Error {
    match error {
        PrepareError::Conflict | PrepareError::Quota | PrepareError::DeviceChanged => {
            coded(error.to_string(), ErrorCode::Conflict)
        }
        PrepareError::Requester => coded(error.to_string(), ErrorCode::Forbidden),
        error @ PrepareError::Database(_) => internal(error),
    }
}
