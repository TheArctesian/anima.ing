//! H113 blind removal proposals and browser-only review of the original route.

mod approval;
mod digest;
mod store;
mod view;

use std::sync::Arc;

use async_graphql::{Context, ID, InputObject, Object, Result};
use chrono::{DateTime, Utc};
use serde::Serialize;
use sqlx::PgConnection;

use crate::{
    api_errors::{ErrorCode, FieldError, coded, internal, invalid, pool, schema_dependency},
    clock::Clock,
    fleet::access::{
        Authenticated, Identity, Permission, SameOrigin, Scope, TokenKind, operator_only,
    },
    ids::{ApplicationId, DeviceId, RouteId},
    work::routes::{
        self, Route,
        graphql::to_graphql,
        names::{NameRules, RouteName},
    },
};

use super::super::approval as browser;
use view::{
    HostingRouteRemovalCapability, HostingRouteRemovalRequest, HostingRouteRemovalReview,
    HostingRouteRemovalReviewIssue, request_view,
};

#[derive(Default)]
pub struct RouteRemovalQuery;

#[Object(name = "HostingRouteRemovalQuery")]
impl RouteRemovalQuery {
    #[graphql(guard = "Authenticated")]
    #[expect(
        clippy::unused_async,
        clippy::unused_async_trait_impl,
        reason = "async-graphql resolvers must be async; this one can fail"
    )]
    async fn hosting_route_removal_capability(
        &self,
        ctx: &Context<'_>,
    ) -> Result<HostingRouteRemovalCapability> {
        let identity = operator_only(ctx, "hostingRouteRemovalCapability")?;
        let local = browser::self_hosted(ctx)?;
        let may_review = ctx.data_opt::<SameOrigin>().is_some()
            && identity.is_person_in_browser()
            && identity.scope() == Scope::Write;
        let can_prepare = can_request(identity);
        Ok(HostingRouteRemovalCapability {
            can_prepare,
            can_approve: local && may_review,
            blocker: (can_prepare || may_review).then(|| view::blocker(local)),
        })
    }

    #[graphql(guard = "Authenticated")]
    async fn hosting_route_removal_request(
        &self,
        ctx: &Context<'_>,
        id: ID,
    ) -> Result<Option<HostingRouteRemovalRequest>> {
        let who = principal(ctx, "hostingRouteRemovalRequest")?;
        let now = clock(ctx)?.now();
        let local = browser::self_hosted(ctx)?;
        let row = store::read(
            pool(ctx)?,
            (who.operator, Some(who.requester)),
            parse(&id, "id")?,
            now,
        )
        .await
        .map_err(internal)?;
        Ok(row.as_ref().map(|row| request_view(row, now, local)))
    }

    /// Review one exact route removal from a same-origin operator browser, never an API key.
    #[graphql(guard = "Authenticated")]
    async fn hosting_route_removal_review(
        &self,
        ctx: &Context<'_>,
        id: ID,
    ) -> Result<Option<HostingRouteRemovalReview>> {
        review(ctx, id).await
    }
}

#[derive(Default)]
pub struct RouteRemovalMutation;

#[Object(name = "HostingRouteRemovalMutation")]
impl RouteRemovalMutation {
    #[graphql(guard = "Authenticated")]
    async fn prepare_hosting_route_removal(
        &self,
        ctx: &Context<'_>,
        input: HostingRouteRemovalInput,
    ) -> Result<HostingRouteRemovalRequest> {
        let who = principal(ctx, "prepareHostingRouteRemoval")?;
        let intent = Intent {
            route: parse(&input.route_id, "routeId")?,
            name: RouteName::parse(&input.expected_name, &NameRules::default())
                .map_err(|error| invalid(&[FieldError::new("expectedName", error.to_string())]))?
                .to_string(),
            application: parse(&input.application_id, "applicationId")?,
            device: parse(&input.device_id, "deviceId")?,
        };
        let digest = digest::proposal(&intent)?;
        let now = clock(ctx)?.now();
        let row = store::prepare(pool(ctx)?, who, (&intent, digest.as_ref()), now)
            .await
            .map_err(|error| match error {
                store::PrepareError::Quota => coded(
                    "Too many pending route removal requests.",
                    ErrorCode::Conflict,
                ),
                error @ store::PrepareError::Database(_) => internal(error),
            })?;
        Ok(request_view(&row, now, browser::self_hosted(ctx)?))
    }

    /// Approve the exact route removal with a fresh factor in a self-hosted browser, never an API key.
    #[graphql(guard = "Authenticated")]
    async fn approve_hosting_route_removal(
        &self,
        ctx: &Context<'_>,
        input: HostingRouteRemovalApproval,
    ) -> Result<HostingRouteRemovalRequest> {
        approval::approve(ctx, input).await
    }
}

#[derive(InputObject)]
struct HostingRouteRemovalInput {
    route_id: ID,
    expected_name: String,
    application_id: ID,
    device_id: ID,
}

#[derive(InputObject)]
struct HostingRouteRemovalApproval {
    id: ID,
    revision: i32,
    review_digest: String,
    totp_code: String,
}

#[derive(Serialize)]
struct Intent {
    route: RouteId,
    name: String,
    application: ApplicationId,
    device: DeviceId,
}

impl From<&store::Request> for Intent {
    fn from(request: &store::Request) -> Self {
        Self {
            route: request.route_id,
            name: request.expected_name.clone(),
            application: request.application_id,
            device: request.device_id,
        }
    }
}

async fn review(ctx: &Context<'_>, id: ID) -> Result<Option<HostingRouteRemovalReview>> {
    let identity = reviewer(ctx, "hostingRouteRemovalReview")?;
    let id = parse(&id, "id")?;
    let owner = identity.operator().ok_or_else(unavailable)?.id;
    let now = clock(ctx)?.now();
    let db = pool(ctx)?;
    let local = browser::self_hosted(ctx)?;
    let Some(row) = store::read(db, (owner, None), id, now)
        .await
        .map_err(internal)?
    else {
        return Ok(None);
    };
    let mut result = HostingRouteRemovalReview {
        request: request_view(&row, now, local),
        target: None,
        review_digest: None,
        issue: None,
    };
    if row.removed_at.is_none() && row.expires_at > now {
        let target = snapshot(&mut *db.acquire().await.map_err(internal)?, &row).await?;
        if let Some((route, traffic)) = target {
            result.target = Some(view::target(&route, traffic, now));
            if local {
                result.review_digest = Some(digest::encode(
                    digest::review(ctx, owner, &row, &route)?.as_ref(),
                ));
            }
        } else {
            result.issue = Some(HostingRouteRemovalReviewIssue::TargetChangedOrMissing);
        }
    }
    Ok(Some(result))
}

async fn snapshot(
    conn: &mut PgConnection,
    request: &store::Request,
) -> Result<Option<(Route, bool)>> {
    let intent = Intent::from(request);
    let claimed_digest = digest::proposal(&intent)?;
    if claimed_digest.as_ref() != request.proposal_digest.as_slice() {
        return Ok(None);
    }
    let route = routes::removal_snapshot(conn, request.route_id)
        .await
        .map_err(to_graphql)?;
    Ok(route.filter(|(route, _)| {
        route.name.as_str() == intent.name
            && route.application == intent.application
            && route.device == intent.device
    }))
}

fn principal(ctx: &Context<'_>, root: &str) -> Result<store::Principal> {
    let identity = operator_only(ctx, root)?;
    let operator = identity
        .operator()
        .filter(|_| can_request(identity))
        .ok_or_else(|| {
            coded(
                "This credential cannot use route removal requests.",
                ErrorCode::Forbidden,
            )
        })?;
    Ok(store::Principal {
        operator: operator.id,
        requester: identity.hosting_requester(),
    })
}

fn can_request(identity: &Identity) -> bool {
    identity.scope() == Scope::Write
        && match identity.kind() {
            TokenKind::Login | TokenKind::CommandLine => true,
            TokenKind::ApiKey => identity
                .permissions()
                .contains(&Permission::HostingRouteRemovalRequest),
            _ => false,
        }
}

fn reviewer<'a>(ctx: &Context<'a>, root: &str) -> Result<&'a Identity> {
    let identity = browser::reviewer(ctx, root)?;
    if ctx.data_opt::<SameOrigin>().is_none() {
        return Err(coded(
            "Open the request from this hub's signed-in browser page.",
            ErrorCode::Forbidden,
        ));
    }
    Ok(identity)
}

fn clock<'a>(ctx: &Context<'a>) -> Result<&'a Arc<dyn Clock>> {
    schema_dependency(ctx)
}

fn parse<T: std::str::FromStr>(id: &ID, field: &'static str) -> Result<T> {
    id.parse()
        .map_err(|_| invalid(&[FieldError::new(field, "Choose a valid ID.")]))
}

fn unavailable() -> async_graphql::Error {
    coded(
        "That route removal request is unavailable.",
        ErrorCode::NotFound,
    )
}
