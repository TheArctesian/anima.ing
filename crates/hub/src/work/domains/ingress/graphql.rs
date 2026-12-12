#![expect(
    clippy::unused_async_trait_impl,
    reason = "the async-graphql Enum derive generates async trait impls"
)]

use std::{net::IpAddr, sync::Arc};

use async_graphql::{Context, Enum, ID, InputObject, Object, Result, SimpleObject};
use chrono::{DateTime, Utc};
use uuid::Uuid;

use super::{
    super::graphql::principal,
    guidance::Guidance,
    store::{self, Decision, Draft, Error, Proposal},
};
use crate::{
    api_errors::{ErrorCode, FieldError, coded, internal, invalid, pool, schema_dependency},
    clock::Clock,
    config::Config,
    fleet::access::Authenticated,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Enum)]
enum HostingDomainIngressMode {
    ManualDns,
    PublicOrigin,
    CloudflareTunnel,
}

#[derive(Clone, Copy, PartialEq, Eq, Enum)]
enum HostingIngressState {
    PendingReview,
    Selected,
    Expired,
    RequesterUnavailable,
}

#[derive(Clone, Copy, PartialEq, Eq, Enum)]
enum HostingIngressAvailabilityReason {
    PublicProbeReviewRequired,
    ProviderScopeReviewRequired,
}

#[derive(Clone, Copy, PartialEq, Eq, Enum)]
enum HostingIngressRecordKind {
    A,
    Aaaa,
}

#[derive(Clone, Copy, PartialEq, Eq, Enum)]
enum HostingIngressEvidence {
    Pending,
    Unknown,
}

#[derive(Clone, Copy, PartialEq, Eq, Enum)]
enum HostingIngressGuidanceState {
    Proposed,
    Selected,
    Previous,
}

#[derive(InputObject)]
struct HostingDomainIngressInput {
    connection_id: ID,
    mode: HostingDomainIngressMode,
    expected_revision: Option<i32>,
}

#[derive(InputObject)]
struct HostingDomainIngressSelection {
    connection_id: ID,
    request_id: ID,
    digest: String,
    expected_revision: Option<i32>,
}

#[derive(SimpleObject)]
struct HostingIngressModeAvailability {
    mode: HostingDomainIngressMode,
    available: bool,
    reason: Option<HostingIngressAvailabilityReason>,
}

#[derive(SimpleObject)]
struct HostingIngressRecord {
    kind: HostingIngressRecordKind,
    value: String,
}

#[derive(SimpleObject)]
struct HostingIngressProposal {
    id: ID,
    connection_id: ID,
    zone: String,
    mode: HostingDomainIngressMode,
    state: HostingIngressState,
    record: Option<HostingIngressRecord>,
    digest: String,
    expected_revision: Option<i32>,
    revision: Option<i32>,
    review_path: String,
    expires_at: DateTime<Utc>,
    selected_at: Option<DateTime<Utc>>,
    configuration_matches: bool,
    guidance_state: HostingIngressGuidanceState,
}

#[derive(SimpleObject)]
struct HostingDomainIngress {
    connection_id: ID,
    zone: String,
    modes: Vec<HostingIngressModeAvailability>,
    current: Option<HostingIngressProposal>,
    proposal: Option<HostingIngressProposal>,
    dns_proof: HostingIngressEvidence,
    origin_reachability: HostingIngressEvidence,
    certificate: HostingIngressEvidence,
    serving: HostingIngressEvidence,
}

#[derive(Default)]
pub struct Query;

#[Object(name = "HostingDomainIngressQuery")]
impl Query {
    /// Read a selected zone's manual ingress guidance and a scoped proposal.
    #[graphql(guard = "Authenticated")]
    async fn hosting_domain_ingress(
        &self,
        ctx: &Context<'_>,
        connection_id: ID,
        request_id: Option<ID>,
    ) -> Result<Option<HostingDomainIngress>> {
        let who = principal(ctx, "hostingDomainIngress")?;
        let Ok(connection) = connection_id.parse() else {
            return Ok(None);
        };
        let wanted = request_id.and_then(|id| id.parse().ok());
        let Some(found) = store::inspect(pool(ctx)?, who, connection, wanted)
            .await
            .map_err(to_graphql)?
        else {
            return Ok(None);
        };
        let ctx = environment(ctx)?;
        let show = |row| view(row, &found.zone, &ctx);
        Ok(Some(HostingDomainIngress {
            connection_id,
            current: found.current.map(show),
            proposal: found.proposal.map(show),
            zone: found.zone,
            modes: modes(),
            dns_proof: HostingIngressEvidence::Pending,
            origin_reachability: HostingIngressEvidence::Unknown,
            certificate: HostingIngressEvidence::Unknown,
            serving: HostingIngressEvidence::Unknown,
        }))
    }
}

#[derive(Default)]
pub struct Mutation;

#[Object(name = "HostingDomainIngressMutation")]
impl Mutation {
    /// Prepare an exact manual ingress proposal from the Hub's configuration.
    #[graphql(guard = "Authenticated")]
    async fn prepare_hosting_domain_ingress(
        &self,
        ctx: &Context<'_>,
        input: HostingDomainIngressInput,
    ) -> Result<HostingIngressProposal> {
        let who = principal(ctx, "prepareHostingDomainIngress")?;
        match input.mode {
            HostingDomainIngressMode::ManualDns => {}
            HostingDomainIngressMode::PublicOrigin => {
                return Err(coded(
                    "Public origin verification awaits review.",
                    ErrorCode::Unavailable,
                ));
            }
            HostingDomainIngressMode::CloudflareTunnel => {
                return Err(coded(
                    "Cloudflare ingress awaits provider scope review.",
                    ErrorCode::Unavailable,
                ));
            }
        }
        let draft = draft(input.connection_id, input.expected_revision)?;
        let env = environment(ctx)?;
        let (zone, row) = store::prepare(pool(ctx)?, who, draft, env)
            .await
            .map_err(to_graphql)?;
        Ok(view(row, &zone, &env))
    }

    /// Record the exact manual ingress guidance approved by the Hub browser operator.
    #[graphql(guard = "Authenticated")]
    async fn select_hosting_domain_ingress(
        &self,
        ctx: &Context<'_>,
        input: HostingDomainIngressSelection,
    ) -> Result<HostingIngressProposal> {
        let who = principal(ctx, "selectHostingDomainIngress")?;
        if !who.browser {
            return Err(coded(
                "Open the proposal in the signed-in Hub browser.",
                ErrorCode::Forbidden,
            ));
        }
        let draft = draft(input.connection_id, input.expected_revision)?;
        let request = input
            .request_id
            .parse()
            .map_err(|_| to_graphql(Error::Missing))?;
        let decision = Decision {
            draft,
            request,
            digest: &input.digest,
        };
        let env = environment(ctx)?;
        let (zone, row) = store::select(pool(ctx)?, who, decision, env)
            .await
            .map_err(to_graphql)?;
        Ok(view(row, &zone, &env))
    }
}

fn draft(connection: ID, expected: Option<i32>) -> Result<Draft> {
    let connection = connection
        .parse::<Uuid>()
        .map_err(|_| to_graphql(Error::Missing))?;
    if expected.is_some_and(|value| value <= 0) {
        return Err(invalid(&[FieldError::new(
            "expectedRevision",
            "Use a positive revision or omit it for the first selection.",
        )]));
    }
    Ok(Draft {
        connection,
        expected,
    })
}

fn environment<'a>(ctx: &'a Context<'_>) -> Result<store::Context<'a>> {
    Ok(store::Context {
        config: schema_dependency::<Arc<Config>>(ctx)?.as_ref(),
        clock: schema_dependency::<Arc<dyn Clock>>(ctx)?.as_ref(),
    })
}

fn view(row: Proposal, zone: &str, ctx: &store::Context<'_>) -> HostingIngressProposal {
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

fn modes() -> Vec<HostingIngressModeAvailability> {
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

fn to_graphql(error: Error) -> async_graphql::Error {
    match error {
        Error::Missing => coded(error.to_string(), ErrorCode::NotFound),
        Error::RequesterUnavailable => coded(error.to_string(), ErrorCode::Forbidden),
        Error::ReviewerUnavailable => coded(error.to_string(), ErrorCode::Unauthenticated),
        Error::Expired | Error::Changed | Error::RevisionExhausted | Error::Quota => {
            coded(error.to_string(), ErrorCode::Conflict)
        }
        Error::Database(_) => internal(error),
    }
}
