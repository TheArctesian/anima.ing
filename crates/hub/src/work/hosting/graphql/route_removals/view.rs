#![expect(
    clippy::unused_async_trait_impl,
    reason = "the async-graphql Enum derive generates async trait impls"
)]

use async_graphql::{Enum, ID, SimpleObject};
use chrono::{DateTime, Utc};

use crate::work::routes::{
    Route,
    graphql::types::{AccessValue, KindValue, WaitValue},
};

use super::store::Request;

#[derive(Clone, Copy, Eq, PartialEq, Enum)]
enum HostingRouteRemovalState {
    PendingReview,
    Removed,
    Expired,
}

#[derive(Clone, Copy, Eq, PartialEq, Enum)]
pub(super) enum HostingRouteRemovalBlocker {
    OperatorApprovalRequired,
    HostedApprovalUnavailable,
}

#[derive(Clone, Copy, Eq, PartialEq, Enum)]
pub(super) enum HostingRouteRemovalReviewIssue {
    TargetChangedOrMissing,
}

#[derive(Clone, Copy, Eq, PartialEq, Enum)]
enum HostingRouteLocalRecord {
    CertificateAndKey,
    TrafficCounters,
}

#[derive(SimpleObject)]
pub(super) struct HostingRouteRemovalCapability {
    pub(super) can_prepare: bool,
    pub(super) can_approve: bool,
    pub(super) blocker: Option<HostingRouteRemovalBlocker>,
}

#[derive(SimpleObject)]
pub(super) struct HostingRouteRemovalRequest {
    id: ID,
    revision: i32,
    expires_at: DateTime<Utc>,
    review_path: String,
    state: HostingRouteRemovalState,
    blocker: Option<HostingRouteRemovalBlocker>,
    receipt: Option<HostingRouteRemovalReceipt>,
}

#[derive(SimpleObject)]
struct HostingRouteRemovalReceipt {
    route_id: ID,
    removed_at: DateTime<Utc>,
}

#[derive(SimpleObject)]
pub(super) struct HostingRouteRemovalReview {
    pub(super) request: HostingRouteRemovalRequest,
    pub(super) target: Option<HostingRouteRemovalTarget>,
    pub(super) review_digest: Option<String>,
    pub(super) issue: Option<HostingRouteRemovalReviewIssue>,
}

#[derive(SimpleObject)]
pub(super) struct HostingRouteRemovalTarget {
    route_id: ID,
    name: String,
    kind: KindValue,
    access: AccessValue,
    application_id: ID,
    device_id: ID,
    port: Option<i32>,
    listen_port: Option<i32>,
    protocol: Option<String>,
    redirect_host: Option<String>,
    waits_for: Option<WaitValue>,
    local_records: Vec<HostingRouteLocalRecord>,
}

pub(super) const fn blocker(local: bool) -> HostingRouteRemovalBlocker {
    if local {
        HostingRouteRemovalBlocker::OperatorApprovalRequired
    } else {
        HostingRouteRemovalBlocker::HostedApprovalUnavailable
    }
}

pub(super) fn request_view(
    row: &Request,
    now: DateTime<Utc>,
    local: bool,
) -> HostingRouteRemovalRequest {
    let state = if row.removed_at.is_some() {
        HostingRouteRemovalState::Removed
    } else if row.expires_at <= now {
        HostingRouteRemovalState::Expired
    } else {
        HostingRouteRemovalState::PendingReview
    };
    HostingRouteRemovalRequest {
        id: ID(row.id.to_string()),
        revision: row.revision,
        expires_at: row.expires_at,
        review_path: format!("/hosting/route-removals/{}", row.id),
        state,
        blocker: (state == HostingRouteRemovalState::PendingReview).then(|| blocker(local)),
        receipt: row.removed_at.map(|removed_at| HostingRouteRemovalReceipt {
            route_id: ID(row.route_id.to_string()),
            removed_at,
        }),
    }
}

pub(super) fn target(
    route: &Route,
    traffic: bool,
    now: DateTime<Utc>,
) -> HostingRouteRemovalTarget {
    let mut local_records = Vec::new();
    if route.certificate.is_some() {
        local_records.push(HostingRouteLocalRecord::CertificateAndKey);
    }
    if traffic {
        local_records.push(HostingRouteLocalRecord::TrafficCounters);
    }
    HostingRouteRemovalTarget {
        route_id: ID(route.id.to_string()),
        name: route.name.to_string(),
        kind: route.kind.into(),
        access: route.access.into(),
        application_id: ID(route.application.to_string()),
        device_id: ID(route.device.to_string()),
        port: route.port.map(i32::from),
        listen_port: route.listen_port.map(i32::from),
        protocol: route.protocol.clone(),
        redirect_host: redirect_host(route),
        waits_for: route.waits(now).map(Into::into),
        local_records,
    }
}

pub(super) fn redirect_host(route: &Route) -> Option<String> {
    reqwest::Url::parse(route.redirect_to.as_deref()?)
        .ok()?
        .host_str()
        .map(str::to_owned)
}
