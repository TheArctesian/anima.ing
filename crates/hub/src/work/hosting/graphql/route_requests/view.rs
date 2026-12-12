//! Scoped route receipt and current evidence about the exact registered route.
#![expect(
    clippy::unused_async_trait_impl,
    reason = "the GraphQL enum derive generates async trait impls"
)]

use async_graphql::{ComplexObject, Context, Enum, ID, Result, SimpleObject};
use chrono::{DateTime, Utc};

use super::{clock, store};
use crate::{
    api_errors::{internal, pool},
    ids::{ApplicationId, DeviceId, RouteId},
    work::routes::{
        self,
        graphql::{
            to_graphql,
            types::{AccessValue, WaitValue},
        },
    },
};

#[derive(Eq, PartialEq, Clone, Copy, Enum)]
enum HostingRouteRequestState {
    PendingReview,
    Expired,
    Registered,
}

#[derive(Eq, PartialEq, Clone, Copy, Enum)]
enum HostingRouteRequestBlocker {
    OperatorApprovalRequired,
    HostedApprovalUnavailable,
}

#[derive(SimpleObject)]
#[graphql(complex)]
pub(super) struct HostingRouteRequest {
    id: ID,
    revision: i32,
    expires_at: DateTime<Utc>,
    state: HostingRouteRequestState,
    blocker: Option<HostingRouteRequestBlocker>,
    review_path: String,
    name: String,
    application_id: ID,
    device_id: ID,
    device_name: String,
    published_port: i32,
    access: AccessValue,
    same_site_as_hub: bool,
    route_id: Option<ID>,
}

#[ComplexObject]
impl HostingRouteRequest {
    async fn waits_for(&self, ctx: &Context<'_>) -> Result<Option<WaitValue>> {
        let Some(id) = &self.route_id else {
            return Ok(None);
        };
        match routes::get(pool(ctx)?, id.parse::<RouteId>().map_err(internal)?).await {
            Ok(route) if self.matches_route(&route) => {
                Ok(route.waits(clock(ctx)?.now()).map(Into::into))
            }
            Ok(_) => Ok(None),
            Err(routes::Error::NotFound) => Ok(None),
            Err(error) => Err(to_graphql(error)),
        }
    }
}

impl HostingRouteRequest {
    fn matches_route(&self, route: &routes::Route) -> bool {
        self.name == route.name.as_str()
            && self
                .application_id
                .parse::<ApplicationId>()
                .is_ok_and(|id| id == route.application)
            && self
                .device_id
                .parse::<DeviceId>()
                .is_ok_and(|id| id == route.device)
            && route.port.map(i32::from) == Some(self.published_port)
            && route.kind == routes::kinds::Kind::Web
            && route.access == routes::kinds::Access::Private
    }
}

pub(super) fn request_view(
    row: store::Request,
    now: DateTime<Utc>,
    local: bool,
) -> HostingRouteRequest {
    let state = if row.route_id.is_some() {
        HostingRouteRequestState::Registered
    } else if row.expires_at <= now {
        HostingRouteRequestState::Expired
    } else {
        HostingRouteRequestState::PendingReview
    };
    let blocker = (state == HostingRouteRequestState::PendingReview).then_some(if local {
        HostingRouteRequestBlocker::OperatorApprovalRequired
    } else {
        HostingRouteRequestBlocker::HostedApprovalUnavailable
    });
    let intent = row.intent.0;
    HostingRouteRequest {
        id: ID(row.id.to_string()),
        revision: row.revision,
        expires_at: row.expires_at,
        state,
        blocker,
        review_path: format!("/hosting/routes/requests/{}", row.id),
        name: intent.name,
        application_id: ID(intent.application.to_string()),
        device_id: ID(intent.device.to_string()),
        device_name: intent.device_name,
        published_port: i32::from(intent.port),
        access: AccessValue::Private,
        same_site_as_hub: intent.same_site,
        route_id: row.route_id.map(|id| ID(id.to_string())),
    }
}
