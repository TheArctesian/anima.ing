use std::net::IpAddr;

use async_graphql::ID;

use super::{
    super::super::super::ingress::{
        guidance::Guidance,
        store::{self, Proposal},
    },
    HostingDomainIngressMode, HostingIngressAvailabilityReason, HostingIngressGuidanceState,
    HostingIngressModeAvailability, HostingIngressProposal, HostingIngressRecord,
    HostingIngressRecordKind, HostingIngressState,
};

pub(super) fn view(row: Proposal, zone: &str, ctx: &store::Context<'_>) -> HostingIngressProposal {
    let state = if row.confirmed_revision.is_some() {
        HostingIngressState::Selected
    } else if row.expires_at <= ctx.clock.now() {
        HostingIngressState::Expired
    } else if row.requester_id.is_none() {
        HostingIngressState::RequesterUnavailable
    } else {
        HostingIngressState::PendingReview
    };
    let configuration_matches =
        Guidance::derive(ctx.config, zone, row.expected_revision).digest == row.digest;
    let guidance_state = if !configuration_matches {
        HostingIngressGuidanceState::Previous
    } else if row.confirmed_revision.is_some() {
        HostingIngressGuidanceState::Selected
    } else {
        HostingIngressGuidanceState::Proposed
    };
    let record = row.target.and_then(|value| {
        let ip = value.parse::<IpAddr>().ok()?;
        let kind = match ip {
            IpAddr::V4(_) => HostingIngressRecordKind::A,
            IpAddr::V6(_) => HostingIngressRecordKind::Aaaa,
        };
        Some(HostingIngressRecord { kind, value })
    });
    HostingIngressProposal {
        id: ID(row.id.to_string()),
        connection_id: ID(row.connection_id.to_string()),
        zone: zone.to_owned(),
        mode: HostingDomainIngressMode::ManualDns,
        state,
        record,
        digest: row.digest,
        expected_revision: row.expected_revision,
        revision: row.confirmed_revision,
        review_path: format!(
            "/hosting/routes/domain/{}/ingress/{}",
            row.connection_id, row.id
        ),
        expires_at: row.expires_at,
        selected_at: row.confirmed_at,
        configuration_matches,
        guidance_state,
    }
}

pub(super) fn modes() -> Vec<HostingIngressModeAvailability> {
    [
        (HostingDomainIngressMode::ManualDns, None),
        (
            HostingDomainIngressMode::PublicOrigin,
            Some(HostingIngressAvailabilityReason::PublicProbeReviewRequired),
        ),
        (
            HostingDomainIngressMode::CloudflareTunnel,
            Some(HostingIngressAvailabilityReason::ProviderScopeReviewRequired),
        ),
    ]
    .into_iter()
    .map(|(mode, reason)| HostingIngressModeAvailability {
        mode,
        available: reason.is_none(),
        reason,
    })
    .collect()
}
