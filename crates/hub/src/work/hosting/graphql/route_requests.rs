//! H109 exact private route proposals and bounded receipts.
mod approval;
mod observation;
mod store;
mod view;

use std::sync::Arc;

use async_graphql::{Context, ID, InputObject, Object, Result};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use crate::{
    api_errors::{ErrorCode, FieldError, coded, internal, invalid, pool, schema_dependency},
    clock::Clock,
    fleet::access::{Authenticated, Permission, Scope, TokenKind, operator_only},
    ids::{ApplicationId, DeviceId, OperatorId, TokenId},
    work::routes::{
        self,
        graphql::{settings, to_graphql, types::AccessValue},
        names::RouteName,
    },
};

use self::view::{HostingRouteRequest, request_view};
use super::super::approval as browser;

#[derive(Default)]
pub struct RouteRequestQuery;

#[Object(name = "HostingRouteRequestQuery")]
impl RouteRequestQuery {
    /// Read the exact private route request prepared by this credential.
    #[graphql(guard = "Authenticated")]
    async fn hosting_route_request(
        &self,
        ctx: &Context<'_>,
        id: ID,
    ) -> Result<Option<HostingRouteRequest>> {
        let caller = principal(ctx, "hostingRouteRequest")?;
        read(ctx, id, (caller.operator, Some(caller.requester))).await
    }

    /// Review one of this operator's private route requests from a signed-in browser, never an API key.
    #[graphql(guard = "Authenticated")]
    async fn hosting_route_review(
        &self,
        ctx: &Context<'_>,
        id: ID,
    ) -> Result<Option<HostingRouteRequest>> {
        let identity = browser::reviewer(ctx, "hostingRouteReview")?;
        if ctx.data_opt::<crate::fleet::access::SameOrigin>().is_none() {
            return Err(unavailable());
        }
        let owner = identity.operator().ok_or_else(unavailable)?.id;
        read(ctx, id, (owner, None)).await
    }
}

#[derive(Default)]
pub struct RouteRequestMutation;

#[Object(name = "HostingRouteRequestMutation")]
impl RouteRequestMutation {
    /// Prepare one observed private route target for operator review.
    #[graphql(guard = "Authenticated")]
    async fn prepare_hosting_route_request(
        &self,
        ctx: &Context<'_>,
        input: HostingRouteProposalInput,
    ) -> Result<HostingRouteRequest> {
        prepare(ctx, input).await
    }

    /// Approve the exact private route revision using a fresh authenticator code in a self-hosted browser, never an API key.
    #[graphql(guard = "Authenticated")]
    async fn approve_hosting_route_request(
        &self,
        ctx: &Context<'_>,
        input: HostingRouteApprovalInput,
    ) -> Result<HostingRouteRequest> {
        approval::approve(ctx, input).await
    }
}

#[derive(InputObject)]
pub(super) struct HostingRouteProposalInput {
    name: String,
    application_id: ID,
    device_id: ID,
    published_port: i32,
    #[graphql(default_with = "Some(AccessValue::Private)")]
    access: Option<AccessValue>,
}

#[derive(InputObject)]
pub(super) struct HostingRouteApprovalInput {
    pub(super) id: ID,
    pub(super) revision: i32,
    pub(super) totp_code: String,
}

#[derive(Serialize, Deserialize)]
pub(super) struct Intent {
    name: String,
    application: ApplicationId,
    device: DeviceId,
    device_name: String,
    device_revision: DateTime<Utc>,
    port: u16,
    same_site: bool,
    observation: observation::PortObservation,
}

async fn prepare(
    ctx: &Context<'_>,
    input: HostingRouteProposalInput,
) -> Result<HostingRouteRequest> {
    let who = principal(ctx, "prepareHostingRouteRequest")?;
    let (name, application, device, port) = proposal(ctx, &input)?;
    let (machine, observation) =
        observation::observe(ctx, (application, device, port), clock(ctx)?.now()).await?;
    let same_site = name.same_site_as(&settings(ctx)?.names.hub);
    let intent = Intent {
        name: name.to_string(),
        application,
        device,
        device_name: machine.name,
        device_revision: machine.updated_at,
        port,
        same_site,
        observation,
    };
    let now = clock(ctx)?.now();
    let request =
        store::prepare(pool(ctx)?, who, intent, now)
            .await
            .map_err(|error| match error {
                store::PrepareError::Quota => {
                    coded("Too many pending route requests.", ErrorCode::Conflict)
                }
                error @ store::PrepareError::Database(_) => internal(error),
            })?;
    Ok(request_view(request, now, browser::self_hosted(ctx)?))
}

fn proposal(
    ctx: &Context<'_>,
    input: &HostingRouteProposalInput,
) -> Result<(RouteName, ApplicationId, DeviceId, u16)> {
    if input.access == Some(AccessValue::Public) {
        return Err(coded(
            "Public route requests require the reviewed machine consent flow.",
            ErrorCode::Forbidden,
        ));
    }
    routes::routing_here(cfg!(unix)).map_err(to_graphql)?;
    let name = RouteName::parse(&input.name, &settings(ctx)?.names)
        .map_err(|error| to_graphql(error.into()))?;
    let application = parse(&input.application_id, "applicationId")?;
    let device = parse(&input.device_id, "deviceId")?;
    let port = routes::private_web_port(i64::from(input.published_port)).map_err(to_graphql)?;
    Ok((name, application, device, port))
}

async fn read(
    ctx: &Context<'_>,
    id: ID,
    (owner, requester): (OperatorId, Option<TokenId>),
) -> Result<Option<HostingRouteRequest>> {
    let id = parse(&id, "id")?;
    let request = store::read(pool(ctx)?, owner, requester, id)
        .await
        .map_err(internal)?;
    let now = clock(ctx)?.now();
    let local = browser::self_hosted(ctx)?;
    Ok(request.map(|request| request_view(request, now, local)))
}

fn principal(ctx: &Context<'_>, root: &str) -> Result<store::Principal> {
    let identity = operator_only(ctx, root)?;
    let can_request = match identity.kind() {
        TokenKind::ApiKey => identity
            .permissions()
            .contains(&Permission::HostingRouteRequest),
        TokenKind::Login | TokenKind::CommandLine => true,
        _ => false,
    };
    if identity.scope() != Scope::Write || !can_request {
        return Err(unavailable());
    }
    Ok(store::Principal {
        operator: identity.operator().ok_or_else(unavailable)?.id,
        requester: identity.hosting_requester(),
    })
}

fn clock<'a>(ctx: &Context<'a>) -> Result<&'a Arc<dyn Clock>> {
    schema_dependency(ctx)
}

fn parse<T: std::str::FromStr>(value: &ID, field: &'static str) -> Result<T> {
    value
        .parse()
        .map_err(|_| invalid(&[FieldError::new(field, "Choose a valid ID.")]))
}

fn changed() -> async_graphql::Error {
    coded(
        "The observed route target changed. Prepare it again.",
        ErrorCode::Conflict,
    )
}

fn unavailable() -> async_graphql::Error {
    coded(
        "This route request is unavailable to the current credential.",
        ErrorCode::Forbidden,
    )
}
