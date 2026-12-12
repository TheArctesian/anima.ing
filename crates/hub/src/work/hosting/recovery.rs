//! Recover existing applies using the exact stored requester or audit owner (H77).
#![expect(
    clippy::unused_async_trait_impl,
    reason = "the GraphQL enum derive generates async trait impls"
)]

mod cursor;
mod store;

use std::sync::Arc;

use async_graphql::{Context, Enum, ID, InputObject, Result, SimpleObject};
use chrono::{DateTime, Utc};
use serde::Serialize;
use uuid::Uuid;

use crate::{
    api_errors::{ErrorCode, FieldError, coded, internal, invalid, pool, schema_dependency},
    clock::Clock,
    fleet::{
        access::{Permission, SameOrigin, Scope as TokenScope, TokenKind, operator_only},
        credentials::Vault,
    },
    ids::{DeviceId, OperatorId, TokenId},
    work::jobs::{State, graphql::WorkJobState},
};

const ROOT: &str = "hostingApplyRecovery";
const DEFAULT_FIRST: i32 = 25;

#[derive(InputObject)]
pub(super) struct HostingApplyRecoveryInput {
    device_id: Option<ID>,
    application_id: Option<ID>,
    state: Option<WorkJobState>,
    source: Option<HostingApplyRecoverySource>,
    #[graphql(default_with = "Some(DEFAULT_FIRST)")]
    first: Option<i32>,
    after: Option<String>,
}

#[derive(Clone, Copy, Eq, PartialEq, Enum, Serialize)]
enum HostingApplyRecoverySource {
    Handoff,
    Direct,
}

#[derive(Clone, Copy, Eq, PartialEq, Enum)]
enum HostingApplyRecoveryFailure {
    ApplyFailed,
    ApplyStopped,
}

#[derive(Clone, Copy, Eq, PartialEq, Enum)]
enum HostingObservedApplyHealth {
    Healthy,
    Unhealthy,
    NoCheck,
    NotWaited,
    Unknown,
}

#[derive(SimpleObject)]
struct HostingApplyRecovery {
    operation_id: ID,
    request_id: Option<ID>,
    application_id: ID,
    device_id: ID,
    queued_at: DateTime<Utc>,
    source: HostingApplyRecoverySource,
    state: WorkJobState,
    failure: Option<HostingApplyRecoveryFailure>,
    observed_health: Option<HostingObservedApplyHealth>,
}

#[derive(SimpleObject)]
pub(super) struct HostingApplyRecoveryPage {
    rows: Vec<HostingApplyRecovery>,
    next_cursor: Option<String>,
}

#[derive(Serialize)]
struct Scope {
    operator: OperatorId,
    requester: TokenId,
    browser: bool,
    direct: bool,
}

#[derive(Serialize)]
struct Selection {
    device: Option<DeviceId>,
    application: Option<Uuid>,
    state: Option<&'static str>,
    source: Option<HostingApplyRecoverySource>,
    limit: i64,
}

impl Scope {
    fn authorized(ctx: &Context<'_>) -> Result<Self> {
        let identity = operator_only(ctx, ROOT)?;
        let browser = identity.is_person_in_browser() && ctx.data_opt::<SameOrigin>().is_some();
        let bearer = matches!(
            identity.kind(),
            TokenKind::Login | TokenKind::CommandLine | TokenKind::ApiKey
        );
        if identity.scope() != TokenScope::Write || !(browser || bearer) {
            return Err(refused());
        }
        if identity.kind() == TokenKind::ApiKey
            && !identity.permissions().contains(&Permission::HostingRequest)
        {
            return Err(refused());
        }
        let operator = identity.operator().ok_or_else(refused)?;
        Ok(Self {
            operator: operator.id,
            requester: identity.hosting_requester(),
            browser,
            direct: browser || identity.kind() == TokenKind::Login,
        })
    }
}

impl Selection {
    fn new(input: &HostingApplyRecoveryInput, scope: &Scope) -> Result<Self> {
        if input.source == Some(HostingApplyRecoverySource::Direct) && !scope.direct {
            return Err(refused());
        }
        let first = input.first.unwrap_or(DEFAULT_FIRST);
        if !(1..=50).contains(&first) {
            return Err(invalid(&[FieldError::new(
                "first",
                "Choose between 1 and 50 rows.",
            )]));
        }
        Ok(Self {
            device: parse_id(input.device_id.as_ref(), "deviceId")?,
            application: parse_id(input.application_id.as_ref(), "applicationId")?,
            state: input.state.map(WorkJobState::word),
            source: input.source,
            limit: i64::from(first),
        })
    }

    fn handoff(&self) -> bool {
        self.source != Some(HostingApplyRecoverySource::Direct)
    }

    fn direct(&self, scope: &Scope) -> bool {
        scope.direct && self.source != Some(HostingApplyRecoverySource::Handoff)
    }
}

pub(super) async fn read(
    ctx: &Context<'_>,
    input: &HostingApplyRecoveryInput,
) -> Result<HostingApplyRecoveryPage> {
    let scope = Scope::authorized(ctx)?;
    let filter = Selection::new(input, &scope)?;
    let now = schema_dependency::<Arc<dyn Clock>>(ctx)?.now();
    let vault = schema_dependency::<Vault>(ctx)?;
    let context = serde_json::to_vec(&("anima/hosting/apply-recovery/v1", &scope, &filter))
        .map_err(internal)?;
    let prior = input
        .after
        .as_deref()
        .map(|text| cursor::decode(vault, &context, text, now))
        .transpose()?;
    let first_read = prior.as_ref().map_or(now, |value| value.first_read);
    let after = prior.map(|value| value.after);
    let mut rows = store::page(pool(ctx)?, (&scope, &filter), (first_read, now), after)
        .await
        .map_err(internal)?;
    let more = i64::try_from(rows.len()).is_ok_and(|count| count > filter.limit);
    if more {
        rows.pop();
    }
    let next_cursor = rows
        .last()
        .filter(|_| more)
        .map(|row| {
            cursor::encode(
                vault,
                &context,
                &cursor::Cursor {
                    first_read,
                    after: row.position(),
                },
            )
        })
        .transpose()?;
    Ok(HostingApplyRecoveryPage {
        rows: rows.into_iter().map(view).collect::<Result<_>>()?,
        next_cursor,
    })
}

fn view(row: store::Row) -> Result<HostingApplyRecovery> {
    let state = State::from_stored(&row.state).ok_or_else(invalid_record)?;
    let application = row
        .application_id
        .parse::<Uuid>()
        .map_err(|_| invalid_record())?;
    let failure = match state {
        State::Failed => Some(HostingApplyRecoveryFailure::ApplyFailed),
        State::Stopped => Some(HostingApplyRecoveryFailure::ApplyStopped),
        _ => None,
    };
    Ok(HostingApplyRecovery {
        operation_id: ID(row.operation_id.to_string()),
        request_id: row.request_id.map(|id| ID(id.to_string())),
        application_id: ID(application.to_string()),
        device_id: ID(row.device_id.to_string()),
        queued_at: row.queued_at,
        source: if row.request_id.is_some() {
            HostingApplyRecoverySource::Handoff
        } else {
            HostingApplyRecoverySource::Direct
        },
        state: state.into(),
        failure,
        observed_health: row.health.as_deref().map(health),
    })
}

fn health(value: &str) -> HostingObservedApplyHealth {
    match value {
        "healthy" => HostingObservedApplyHealth::Healthy,
        "unhealthy" => HostingObservedApplyHealth::Unhealthy,
        "no_check" => HostingObservedApplyHealth::NoCheck,
        "not_waited" => HostingObservedApplyHealth::NotWaited,
        _ => HostingObservedApplyHealth::Unknown,
    }
}

fn parse_id<T: std::str::FromStr>(value: Option<&ID>, label: &'static str) -> Result<Option<T>> {
    value
        .map(|id| {
            id.parse()
                .map_err(|_| invalid(&[FieldError::new(label, "Choose a valid ID.")]))
        })
        .transpose()
}

fn invalid_record() -> async_graphql::Error {
    coded("The install record is unavailable.", ErrorCode::Internal)
}

fn refused() -> async_graphql::Error {
    coded(
        "This credential cannot read that install history.",
        ErrorCode::Forbidden,
    )
}
