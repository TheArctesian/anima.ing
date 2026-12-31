#![expect(
    clippy::unused_async_trait_impl,
    reason = "the async-graphql Enum derive generates async trait impls"
)]

pub mod ingress;

use std::sync::Arc;

use async_graphql::{Context, Enum, ID, InputObject, Object, Result, SimpleObject};
use chrono::{DateTime, Utc};

use super::store::{self, Error, Principal, Request, Selection};
use crate::{
    api_errors::{ErrorCode, FieldError, coded, internal, invalid, pool, schema_dependency},
    clock::Clock,
    fleet::access::{Authenticated, SameOrigin, Scope, operator_only},
    work::routes::names::{NameRules, RouteName},
};

#[derive(Clone, Copy, PartialEq, Eq, Enum)]
enum HostingDomainProvider {
    Manual,
    Cloudflare,
}

#[derive(Clone, Copy, PartialEq, Eq, Enum)]
enum HostingDomainState {
    PendingReview,
    PendingDnsProof,
    Expired,
    RequesterUnavailable,
}

#[derive(InputObject)]
struct HostingDomainInput {
    provider: HostingDomainProvider,
    zone: Option<String>,
}

#[derive(SimpleObject)]
struct HostingDomainConnection {
    id: ID,
    provider: HostingDomainProvider,
    proposed_zone: Option<String>,
    zone: Option<String>,
    state: HostingDomainState,
    expires_at: DateTime<Utc>,
    review_path: String,
    account: Option<String>,
    capabilities: Vec<String>,
    selected_at: Option<DateTime<Utc>>,
    last_verified_at: Option<DateTime<Utc>>,
    credential_expires_at: Option<DateTime<Utc>>,
    reconnect_reason: Option<String>,
}

impl HostingDomainConnection {
    fn new(row: Request, now: DateTime<Utc>) -> Self {
        let state = if row.zone.is_some() {
            HostingDomainState::PendingDnsProof
        } else if row.expires_at <= now {
            HostingDomainState::Expired
        } else if row.requester_id.is_none() {
            HostingDomainState::RequesterUnavailable
        } else {
            HostingDomainState::PendingReview
        };
        Self {
            id: ID(row.id.to_string()),
            provider: HostingDomainProvider::Manual,
            proposed_zone: row.proposed_zone,
            zone: row.zone,
            state,
            expires_at: row.expires_at,
            review_path: format!("/hosting/routes/domain/{}", row.id),
            account: None,
            capabilities: Vec::new(),
            selected_at: row.selected_at,
            last_verified_at: None,
            credential_expires_at: None,
            reconnect_reason: None,
        }
    }
}

#[derive(Default)]
pub struct Query;

#[Object(name = "HostingDomainQuery")]
impl Query {
    /// The confirmed manual zones visible to this credential, at most 100 ordered by DNS name.
    #[graphql(guard = "Authenticated")]
    async fn hosting_domain_zones(
        &self,
        ctx: &Context<'_>,
    ) -> Result<Vec<HostingDomainConnection>> {
        let who = principal(ctx, "hostingDomainZones")?;
        let rows = store::zones(pool(ctx)?, who).await.map_err(to_graphql)?;
        let now = now(ctx)?;
        Ok(rows
            .into_iter()
            .map(|row| HostingDomainConnection::new(row, now))
            .collect())
    }

    /// One visible connection request, or null for an unknown or foreign ID.
    #[graphql(guard = "Authenticated")]
    async fn hosting_domain_status(
        &self,
        ctx: &Context<'_>,
        id: ID,
    ) -> Result<Option<HostingDomainConnection>> {
        let who = principal(ctx, "hostingDomainStatus")?;
        let Ok(id) = id.parse() else {
            return Ok(None);
        };
        let row = store::request(pool(ctx)?, who, id)
            .await
            .map_err(to_graphql)?;
        let now = now(ctx)?;
        Ok(row.map(|row| HostingDomainConnection::new(row, now)))
    }
}

#[derive(Default)]
pub struct Mutation;

#[Object(name = "HostingDomainMutation")]
impl Mutation {
    /// Prepare a manual domain connection for browser review.
    #[graphql(guard = "Authenticated")]
    async fn prepare_hosting_domain_connection(
        &self,
        ctx: &Context<'_>,
        input: HostingDomainInput,
    ) -> Result<HostingDomainConnection> {
        let who = principal(ctx, "prepareHostingDomainConnection")?;
        if input.provider == HostingDomainProvider::Cloudflare {
            return Err(coded(
                "A Cloudflare account is connected with its token (connectDnsAccount), not with this request.",
                ErrorCode::Unavailable,
            ));
        }
        let zone = input.zone.as_deref().map(normalize).transpose()?;
        let now = now(ctx)?;
        let row = store::prepare(pool(ctx)?, who, zone.as_ref().map(RouteName::as_str), now)
            .await
            .map_err(to_graphql)?;
        Ok(HostingDomainConnection::new(row, now))
    }

    /// The signed-in browser operator selects the exact zone, never an API key. DNS proof remains pending.
    #[graphql(guard = "Authenticated")]
    async fn select_hosting_domain_zone(
        &self,
        ctx: &Context<'_>,
        id: ID,
        zone: String,
    ) -> Result<HostingDomainConnection> {
        let who = principal(ctx, "selectHostingDomainZone")?;
        if !who.browser {
            return Err(coded(
                "Open the request in the signed-in Hub browser.",
                ErrorCode::Forbidden,
            ));
        }
        let id = id.parse().map_err(|_| to_graphql(Error::Missing))?;
        let zone = normalize(&zone)?;
        let clock = schema_dependency::<Arc<dyn Clock>>(ctx)?;
        let selection = Selection {
            id,
            zone: zone.as_str(),
        };
        let row = store::select(pool(ctx)?, who, selection, clock.as_ref())
            .await
            .map_err(to_graphql)?;
        Ok(HostingDomainConnection::new(row, clock.now()))
    }
}

pub(super) fn principal(ctx: &Context<'_>, root: &str) -> Result<Principal> {
    let identity = operator_only(ctx, root)?;
    let operator = identity
        .operator()
        .filter(|_| identity.scope() == Scope::Write)
        .ok_or_else(|| {
            coded(
                "A write credential is required for domain connection requests.",
                ErrorCode::Forbidden,
            )
        })?;
    Ok(Principal {
        operator: operator.id,
        requester: identity.hosting_requester(),
        browser: identity.is_person_in_browser() && ctx.data_opt::<SameOrigin>().is_some(),
    })
}

fn normalize(text: &str) -> Result<RouteName> {
    RouteName::parse(text, &NameRules::default())
        .map_err(|error| invalid(&[FieldError::new("zone", error.to_string())]))
}

fn now(ctx: &Context<'_>) -> Result<DateTime<Utc>> {
    Ok(schema_dependency::<Arc<dyn Clock>>(ctx)?.now())
}

fn to_graphql(error: Error) -> async_graphql::Error {
    match error {
        Error::Missing => coded(error.to_string(), ErrorCode::NotFound),
        Error::RequesterUnavailable => coded(error.to_string(), ErrorCode::Forbidden),
        Error::ReviewerUnavailable => coded(error.to_string(), ErrorCode::Unauthenticated),
        Error::Expired | Error::DifferentZone | Error::Quota => {
            coded(error.to_string(), ErrorCode::Conflict)
        }
        Error::Database(_) => internal(error),
    }
}
