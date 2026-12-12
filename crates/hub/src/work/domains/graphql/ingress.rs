#![expect(
    clippy::unused_async_trait_impl,
    reason = "the async-graphql Enum derive generates async trait impls"
)]

mod preview;
mod view;

use std::sync::Arc;

use async_graphql::{Context, Enum, ID, InputObject, Object, Result, SimpleObject};
use chrono::{DateTime, Utc};
use uuid::Uuid;

use super::{
    super::ingress::store::{self, Decision, Draft, Error},
    principal,
};
use view::{modes, view};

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

    /// Preview the desired manual wildcard record for the currently reviewed ingress.
    #[graphql(guard = "Authenticated")]
    async fn hosting_domain_wildcard_preview(
        &self,
        ctx: &Context<'_>,
        connection_id: ID,
        expected_ingress_revision: i32,
    ) -> Result<Option<preview::HostingDomainWildcardPreview>> {
        preview::read(ctx, &connection_id, expected_ingress_revision).await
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
        let draft = draft(&input.connection_id, input.expected_revision)?;
        let env = environment(ctx)?;
        let (zone, row) = store::prepare(pool(ctx)?, who, draft, env)
            .await
            .map_err(to_graphql)?;
        Ok(view(row, &zone, &env))
    }

    /// Record the exact manual ingress guidance approved by the Hub browser operator, never an API key.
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
        let draft = draft(&input.connection_id, input.expected_revision)?;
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

fn draft(connection: &ID, expected: Option<i32>) -> Result<Draft> {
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
