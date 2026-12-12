//! Exact H89 configuration grants, distinct from History and other Hosting permissions.

use async_graphql::{ID, InputObject, Object};
use chrono::{DateTime, Utc};
use serde::Serialize;
use sqlx::{FromRow, PgConnection, PgPool};
use uuid::Uuid;

use crate::{
    api_errors::FieldError,
    clock::Clock,
    ids::{ApiKeyId, DeviceId, OperatorId},
};

use super::{
    Error, Permission, Wanted,
    history::{self, ApplicationHistoryScope, ApplicationHistoryScopeInput},
};

pub(super) const FIELD: &str = "applicationConfiguration";

#[derive(InputObject)]
pub struct ApplicationConfigurationScopeInput {
    application_id: ID,
    device_id: ID,
    expires_at: DateTime<Utc>,
}

#[derive(FromRow, Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct ApplicationConfigurationScope {
    application_id: Uuid,
    device_id: DeviceId,
    expires_at: DateTime<Utc>,
}

#[Object]
impl ApplicationConfigurationScope {
    async fn application_id(&self) -> ID {
        ID(self.application_id.to_string())
    }

    async fn device_id(&self) -> ID {
        ID::from(self.device_id)
    }

    async fn expires_at(&self) -> DateTime<Utc> {
        self.expires_at
    }
}

pub(super) fn checked(
    wanted: &Wanted,
    input: Option<Vec<ApplicationConfigurationScopeInput>>,
) -> Result<Vec<ApplicationHistoryScope>, Error> {
    let pairs = input.map(|input| {
        input
            .into_iter()
            .map(|pair| ApplicationHistoryScopeInput {
                application_id: pair.application_id,
                device_id: pair.device_id,
                expires_at: pair.expires_at,
            })
            .collect()
    });
    history::checked_for(wanted, pairs, (Permission::ApplicationConfiguration, FIELD))
}

fn invalid(message: &'static str) -> Error {
    Error::Invalid(vec![FieldError::new(FIELD, message)])
}

/// Use one lock order even if the operator grants both configuration and history.
pub(super) async fn lock_pairs(
    conn: &mut PgConnection,
    (history, configuration): (&[ApplicationHistoryScope], &[ApplicationHistoryScope]),
) -> Result<(), Error> {
    if configuration.is_empty() {
        return Ok(());
    }
    let mut pairs: Vec<_> = history
        .iter()
        .chain(configuration)
        .map(|scope| (Uuid::from(scope.device_id), scope.application_id))
        .collect();
    pairs.sort_unstable();
    pairs.dedup();
    for (device, app) in pairs {
        sqlx::query("SELECT id FROM devices.devices WHERE id = $1 FOR SHARE")
            .bind(device)
            .execute(&mut *conn)
            .await
            .map_err(Error::Database)?;
        sqlx::query("SELECT application_id FROM jobs.application_machines WHERE application_id = $1 AND device_id = $2 FOR SHARE")
            .bind(app).bind(device).execute(&mut *conn).await.map_err(Error::Database)?;
    }
    Ok(())
}

pub(super) fn check_deadlines(
    scopes: &[ApplicationHistoryScope],
    valid_through: DateTime<Utc>,
    now: DateTime<Utc>,
) -> Result<(), Error> {
    if scopes
        .iter()
        .any(|pair| pair.expires_at <= now || pair.expires_at > valid_through)
    {
        return Err(invalid(
            "Choose an expiry after now and no later than the key or issuer deadline.",
        ));
    }
    Ok(())
}

pub(super) async fn issue(
    conn: &mut PgConnection,
    (id, owner, valid_through): (ApiKeyId, OperatorId, DateTime<Utc>),
    scopes: &[ApplicationHistoryScope],
    clock: &dyn Clock,
) -> Result<(), Error> {
    for scope in scopes {
        let now = clock.now();
        check_deadlines(std::slice::from_ref(scope), valid_through, now)?;
        let issued = sqlx::query(
            "INSERT INTO jobs.application_configuration_grants
                (credential_id, operator_id, application_id, device_id, generation, expires_at)
             SELECT $1, $2, app.application_id, app.device_id, app.history_generation, $5
               FROM jobs.application_machines AS app
               JOIN devices.devices AS device ON device.id = app.device_id AND device.metrics_source = 'daemon'
               JOIN jobs.application_configuration AS recorded ON recorded.application_id = app.application_id
                 AND recorded.device_id = app.device_id AND recorded.generation = app.history_generation
                 AND recorded.revision IS NOT NULL AND recorded.evidence_until > $6
              WHERE app.application_id = $3 AND app.device_id = $4 AND app.history_installed",
        )
        .bind(id).bind(owner).bind(scope.application_id).bind(scope.device_id).bind(scope.expires_at).bind(now)
        .execute(&mut *conn).await.map_err(Error::Database)?;
        if issued.rows_affected() != 1 {
            return Err(invalid(
                "An application and machine pair has no current verified configuration.",
            ));
        }
    }
    Ok(())
}

pub(super) async fn scopes(
    db: &PgPool,
    (id, owner): (ApiKeyId, OperatorId),
) -> Result<Vec<ApplicationConfigurationScope>, Error> {
    sqlx::query_as(
        "SELECT application_id, device_id, expires_at FROM jobs.application_configuration_grants
          WHERE credential_id = $1 AND operator_id = $2 ORDER BY device_id, application_id",
    )
    .bind(id)
    .bind(owner)
    .fetch_all(db)
    .await
    .map_err(Error::Database)
}
