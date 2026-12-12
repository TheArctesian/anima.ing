//! The agent-facing mutation records one inert typed request.
#![expect(
    clippy::unused_async_trait_impl,
    reason = "async-graphql Enum derive generates async trait implementations"
)]

use async_graphql::{Context, Enum, ID, Object, Result, SimpleObject};
use chrono::{DateTime, Utc};

use super::{ReviewTime, authority, input::DeviceThresholdProposalInput, limits};
use crate::{
    api_errors::{ErrorCode, coded, internal, invalid, pool},
    fleet::{
        access::{Authenticated, Identity, TokenKind},
        checks::thresholds::{
            proposal::Change,
            requests::{self, PrepareError, Request, Requester},
        },
    },
};

#[derive(Default)]
pub struct DeviceThresholdPrepareMutation;

#[derive(Clone, Copy, Enum, PartialEq, Eq)]
enum DeviceThresholdOperation {
    Create,
    Update,
    Mute,
    ClearMute,
}

#[derive(Clone, Copy, Enum, PartialEq, Eq)]
enum DeviceThresholdRequestState {
    Pending,
    Approved,
    Expired,
    Ineligible,
}

#[derive(SimpleObject)]
pub(super) struct DeviceThresholdRequest {
    id: ID,
    device_id: ID,
    rule_id: Option<ID>,
    rule_revision: Option<ID>,
    revision: ID,
    operation: DeviceThresholdOperation,
    state: DeviceThresholdRequestState,
    expires_at: DateTime<Utc>,
}

impl DeviceThresholdRequest {
    pub(super) fn ineligible(mut self) -> Self {
        self.state = DeviceThresholdRequestState::Ineligible;
        self
    }

    pub(super) fn of(request: Request, now: (DateTime<Utc>, u64)) -> Self {
        let expired = request.expired_at(now);
        let (operation, target) = match request.proposal.0.change {
            Change::Create { .. } => (DeviceThresholdOperation::Create, None),
            Change::Update { rule, .. } => (DeviceThresholdOperation::Update, Some(rule.id)),
            Change::Mute { rule, .. } => (DeviceThresholdOperation::Mute, Some(rule.id)),
            Change::ClearMute(rule) => (DeviceThresholdOperation::ClearMute, Some(rule.id)),
        };
        let state = if request.approved_at.is_some() {
            DeviceThresholdRequestState::Approved
        } else if expired {
            DeviceThresholdRequestState::Expired
        } else {
            DeviceThresholdRequestState::Pending
        };
        Self {
            id: ID(request.id.to_string()),
            device_id: ID::from(request.device_id),
            rule_id: request
                .approved_rule_id
                .or(target)
                .map(|id| ID(id.to_string())),
            rule_revision: request.approved_rule_revision.map(|id| ID(id.to_string())),
            revision: ID(request.revision.to_string()),
            operation,
            state,
            expires_at: request.expires_at,
        }
    }
}

#[Object]
impl DeviceThresholdPrepareMutation {
    #[graphql(guard = "Authenticated")]
    async fn prepare_device_threshold_change(
        &self,
        ctx: &Context<'_>,
        input: DeviceThresholdProposalInput,
    ) -> Result<DeviceThresholdRequest> {
        if !cfg!(any(test, feature = "test-support")) {
            return Err(authority::unavailable());
        }
        let _permit = limits::projection(ctx)?;
        let identity = ctx.data_opt::<Identity>().filter(|identity| {
            matches!(identity.kind(), TokenKind::ApiKey | TokenKind::CommandLine)
        });
        let Some(identity) = identity else {
            return Err(coded(
                "Prepare this request from an opted-in agent or linked CLI.",
                ErrorCode::Forbidden,
            ));
        };
        let proposal = input.canonical().map_err(|error| invalid(&[error]))?;
        let clock = authority::clock(ctx)?.as_ref();
        let mut tx = pool(ctx)?.begin().await.map_err(internal)?;
        let scope = authority::lock(ctx, &mut tx, proposal.device).await?;
        let now = ReviewTime::sample(ctx)?;
        scope.confirm(now.wall)?;
        let requester = Requester {
            credential: identity.hosting_requester(),
            operator: identity.operator().ok_or_else(authority::unavailable)?.id,
            device: scope.device,
            valid_until: scope.credential_expiry.min(scope.profile.token_expires),
            preparation_boot: ReviewTime::fingerprint(ctx)?,
            elapsed_at_admission: now.elapsed_millis,
        };
        let request = requests::prepare(
            &mut tx,
            &requester,
            (proposal, scope.profile.generation),
            clock,
        )
        .await
        .map_err(prepare_error)?;
        let checked = ReviewTime::sample(ctx)?;
        scope.confirm(checked.wall)?;
        if request.approved_at.is_none() && request.expired_at(checked.now()) {
            return Err(coded(
                "That threshold preparation expired.",
                ErrorCode::Conflict,
            ));
        }
        tx.commit().await.map_err(internal)?;
        Ok(DeviceThresholdRequest::of(request, checked.now()))
    }
}

fn prepare_error(error: PrepareError) -> async_graphql::Error {
    match error {
        PrepareError::Unavailable => authority::unavailable(),
        PrepareError::Changed => coded(
            "That threshold preparation changed or expired.",
            ErrorCode::Conflict,
        ),
        PrepareError::InvalidMute => coded(
            "Choose a mute expiry within 24 hours.",
            ErrorCode::Validation,
        ),
        PrepareError::Capacity => coded(
            "There are too many pending threshold preparations.",
            ErrorCode::Conflict,
        ),
        error => internal(error),
    }
}
