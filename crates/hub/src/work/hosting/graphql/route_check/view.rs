//! Bounded K1 projections and durable receipt types for H111.

#![expect(
    clippy::unused_async_trait_impl,
    reason = "the async-graphql Enum derive generates async trait impls"
)]

use async_graphql::{Enum, ID, SimpleObject};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use crate::{
    ids::{ApplicationId, DeviceId, RouteId},
    work::routes::{
        Route,
        graphql::types::{AccessValue, KindValue, ProofValue, WaitValue},
        proof::{Proof, ProofRule, Read},
    },
};

use super::store::Request;

#[derive(Clone, Copy, PartialEq, Eq, Enum)]
pub(super) enum HostingRouteCheckState {
    PendingReview,
    Checking,
    Checked,
    Expired,
    NotApplied,
    Indeterminate,
}

#[derive(Clone, Copy, PartialEq, Eq, Enum)]
pub(super) enum HostingRouteCheckBlocker {
    OperatorApprovalRequired,
    HostedApprovalUnavailable,
    DnsPolicyUnavailable,
    ReviewStale,
    CheckInProgress,
    CheckOutcomeUnavailable,
}

#[derive(Clone, Copy, PartialEq, Eq, Enum, Serialize, Deserialize)]
pub(super) enum HostingRouteCheckRule {
    ConfiguredPublicAddress,
    HubBoundTxt,
}

#[derive(Clone, Copy, PartialEq, Eq, Enum, Serialize, Deserialize)]
pub(super) enum HostingRouteCheckObservation {
    Verified,
    NotVerified,
}

#[derive(SimpleObject, Serialize, Deserialize)]
pub(super) struct HostingRouteCheckReceipt {
    route_id: ID,
    checked_at: DateTime<Utc>,
    observation: HostingRouteCheckObservation,
    proof: ProofValue,
    failed_reads: i32,
    waits_for: Option<WaitValue>,
}

impl HostingRouteCheckReceipt {
    pub(super) fn new(route: &Route, at: DateTime<Utc>, read: Read) -> Self {
        Self {
            route_id: ID(route.id.to_string()),
            checked_at: at,
            observation: if read == Read::Holds {
                HostingRouteCheckObservation::Verified
            } else {
                HostingRouteCheckObservation::NotVerified
            },
            proof: match route.proof {
                Proof::Waiting => ProofValue::Waiting,
                Proof::Proven => ProofValue::Proven,
                Proof::Lost => ProofValue::Lost,
            },
            failed_reads: i32::try_from(route.failed_reads).unwrap_or(i32::MAX),
            waits_for: route.waits(at).map(Into::into),
        }
    }
}

#[derive(Serialize, Deserialize)]
pub(super) struct Intent {
    pub(super) route: RouteId,
    pub(super) name: String,
    kind: KindValue,
    access: AccessValue,
    pub(super) application: ApplicationId,
    pub(super) device: DeviceId,
    port: Option<u16>,
    listen_port: Option<u16>,
    protocol: Option<String>,
    rule: HostingRouteCheckRule,
}

impl Intent {
    pub(super) fn new(route: &Route, rule: &ProofRule) -> Self {
        Self {
            route: route.id,
            name: route.name.as_str().into(),
            kind: route.kind.into(),
            access: route.access.into(),
            application: route.application,
            device: route.device,
            port: route.port,
            listen_port: route.listen_port,
            protocol: route.protocol.clone(),
            rule: match rule {
                ProofRule::Address(_) => HostingRouteCheckRule::ConfiguredPublicAddress,
                ProofRule::Token { .. } => HostingRouteCheckRule::HubBoundTxt,
            },
        }
    }
}

#[derive(SimpleObject)]
pub(in crate::work) struct HostingRouteCheckRequest {
    id: ID,
    revision: i32,
    expires_at: DateTime<Utc>,
    state: HostingRouteCheckState,
    blocker: Option<HostingRouteCheckBlocker>,
    review_path: String,
    route_id: ID,
    name: String,
    kind: KindValue,
    access: AccessValue,
    application_id: ID,
    device_id: ID,
    port: Option<i32>,
    listen_port: Option<i32>,
    protocol: Option<String>,
    rule: HostingRouteCheckRule,
    receipt: Option<HostingRouteCheckReceipt>,
}

impl HostingRouteCheckRequest {
    pub(super) fn new(
        request: Request,
        now: DateTime<Utc>,
        pending: HostingRouteCheckBlocker,
    ) -> Self {
        use HostingRouteCheckBlocker as Blocker;
        use HostingRouteCheckState as State;

        let (state, blocker) = if request.receipt.is_some() {
            (State::Checked, None)
        } else if request.terminal_at.is_some() {
            (State::NotApplied, Some(Blocker::ReviewStale))
        } else if let Some(deadline) = request.attempt_deadline {
            if deadline <= now {
                (State::Indeterminate, Some(Blocker::CheckOutcomeUnavailable))
            } else {
                (State::Checking, Some(Blocker::CheckInProgress))
            }
        } else if request.expires_at <= now {
            (State::Expired, None)
        } else {
            (State::PendingReview, Some(pending))
        };

        let intent = request.intent.0;
        Self {
            id: ID(request.id.to_string()),
            revision: request.revision,
            expires_at: request.expires_at,
            state,
            blocker,
            review_path: format!("/hosting/routes/check/{}", request.id),
            route_id: ID(intent.route.to_string()),
            name: intent.name,
            kind: intent.kind,
            access: intent.access,
            application_id: ID(intent.application.to_string()),
            device_id: ID(intent.device.to_string()),
            port: intent.port.map(i32::from),
            listen_port: intent.listen_port.map(i32::from),
            protocol: intent.protocol,
            rule: intent.rule,
            receipt: request.receipt.map(|row| row.0),
        }
    }
}
