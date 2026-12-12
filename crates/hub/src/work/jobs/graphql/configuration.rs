//! H89 reads only the recorded declaration of a current installation.

#![expect(
    clippy::unused_async_trait_impl,
    reason = "the GraphQL enum derive generates async trait impls"
)]

use std::sync::Arc;

use async_graphql::{Context, Enum, ID, Result, SimpleObject};
use chrono::{DateTime, Utc};
use daemon_core::wire::application_configuration::{Mode, RestartDeclaration};
use uuid::Uuid;

use crate::{
    api_errors::{ErrorCode, coded, internal, pool, schema_dependency},
    clock::Clock,
    fleet::access::{Permission, Scope, TokenKind, operator_only},
    ids::DeviceId,
    work::jobs::store::configuration::{self, Subject},
};

use super::bad;

#[derive(Clone, Copy, Eq, Enum, PartialEq)]
pub(super) enum ManagedApplicationConfigState {
    Recorded,
    Unavailable,
    Reconciling,
}

#[derive(Clone, Copy, Eq, Enum, PartialEq)]
pub(super) enum ManagedApplicationRestartMode {
    No,
    Always,
    UnlessStopped,
    OnFailure,
}

#[derive(SimpleObject)]
pub(super) struct ManagedApplicationRestartPolicy {
    mode: ManagedApplicationRestartMode,
    failure_limit: Option<String>,
}

#[derive(SimpleObject)]
#[graphql(name = "ManagedApplicationServiceConfig")]
pub(super) struct ManagedApplicationMemberConfig {
    service: String,
    restart_policy: Option<ManagedApplicationRestartPolicy>,
}

#[derive(SimpleObject)]
pub(super) struct ManagedApplicationConfigVersion {
    version: ID,
    recorded_at: DateTime<Utc>,
    services: Vec<ManagedApplicationMemberConfig>,
}

#[derive(SimpleObject)]
pub(super) struct ManagedApplicationConfig {
    application_id: ID,
    device_id: ID,
    state: ManagedApplicationConfigState,
    recorded: Option<ManagedApplicationConfigVersion>,
}

pub(super) async fn read(
    ctx: &Context<'_>,
    (application, device): (ID, ID),
) -> Result<Option<ManagedApplicationConfig>> {
    let identity = operator_only(ctx, "managedApplicationConfig")?;
    let agent = match identity.kind() {
        TokenKind::Login | TokenKind::Browser => false,
        TokenKind::CommandLine if identity.linked_command_line() => false,
        TokenKind::ApiKey
            if identity.scope() == Scope::Write
                && identity
                    .permissions()
                    .contains(&Permission::ApplicationConfiguration) =>
        {
            true
        }
        _ => return Err(forbidden()),
    };
    let subject = Subject {
        token: identity.hosting_requester(),
        owner: identity.operator().ok_or_else(forbidden)?.id,
        app: canonical(&application).ok_or_else(|| bad("applicationId"))?,
        device: DeviceId::from(canonical(&device).ok_or_else(|| bad("deviceId"))?),
        agent,
    };
    let clock = schema_dependency::<Arc<dyn Clock>>(ctx)?;
    let Some(row) = configuration::read(pool(ctx)?, subject, clock.now())
        .await
        .map_err(internal)?
    else {
        return Ok(None);
    };
    let now = clock.now();
    if row.authorization_until.is_some_and(|until| until <= now) {
        return Ok(None);
    }
    let recorded = row
        .revision
        .zip(row.recorded_at)
        .zip(row.services)
        .filter(|_| row.evidence_until.is_some_and(|until| until > now))
        .map(
            |((revision, recorded_at), services)| ManagedApplicationConfigVersion {
                version: ID(revision.to_string()),
                recorded_at,
                services: services.0.into_iter().map(service).collect(),
            },
        );
    let state = if recorded.is_some() {
        ManagedApplicationConfigState::Recorded
    } else if row.reconciling {
        ManagedApplicationConfigState::Reconciling
    } else {
        ManagedApplicationConfigState::Unavailable
    };
    Ok(Some(ManagedApplicationConfig {
        application_id: application,
        device_id: device,
        state,
        recorded,
    }))
}

fn canonical(value: &ID) -> Option<Uuid> {
    let parsed = value.parse::<Uuid>().ok()?;
    (!parsed.is_nil() && parsed.to_string() == value.as_str()).then_some(parsed)
}

fn forbidden() -> async_graphql::Error {
    coded(
        "This credential cannot read application configuration.",
        ErrorCode::Forbidden,
    )
}

fn service(value: RestartDeclaration) -> ManagedApplicationMemberConfig {
    ManagedApplicationMemberConfig {
        service: value.service,
        restart_policy: value
            .restart_policy
            .map(|policy| ManagedApplicationRestartPolicy {
                mode: match policy.mode {
                    Mode::No => ManagedApplicationRestartMode::No,
                    Mode::Always => ManagedApplicationRestartMode::Always,
                    Mode::UnlessStopped => ManagedApplicationRestartMode::UnlessStopped,
                    Mode::OnFailure => ManagedApplicationRestartMode::OnFailure,
                },
                failure_limit: policy.failure_limit,
            }),
    }
}
