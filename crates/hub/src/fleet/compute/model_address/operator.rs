//! The operator's model-address catalogue and credential controls.

use std::sync::Arc;

use async_graphql::{Context, ID, Object, Result};
use chrono::{DateTime, Utc};
use serde_json::json;
use sqlx::PgConnection;

use super::{
    catalog,
    graphql::{client, models},
};
use crate::{
    api_errors::{ErrorCode, begin, coded, commit, internal, schema_dependency},
    clock::Clock,
    fleet::{
        access::{Authenticated, person_only},
        credentials::Secret,
        events::{self, ActorKind, AuditAction, AuditTarget, NewAudit, Operator},
    },
    ids::DeviceId,
};

#[derive(Default)]
pub struct Query;

#[Object(name = "ModelAddressCatalogQuery")]
impl Query {
    /// Available models and aliases from validated copies on nodes that permit model work.
    #[graphql(guard = "Authenticated")]
    async fn model_address_models(
        &self,
        ctx: &Context<'_>,
    ) -> Result<Vec<catalog::ModelAddressModel>> {
        models(ctx).await
    }
}

#[derive(Default)]
pub struct Mutation;

/// A credential returned once, to the signing-in operator.
pub struct IssuedModelAddressCredential {
    device: ID,
    value: Secret,
}

#[Object]
impl IssuedModelAddressCredential {
    async fn device(&self) -> &ID {
        &self.device
    }

    #[expect(
        clippy::unused_async,
        clippy::unused_async_trait_impl,
        reason = "async-graphql requires async field resolvers"
    )]
    async fn value(&self) -> Result<&str> {
        std::str::from_utf8(self.value.expose()).map_err(internal)
    }
}

#[Object(name = "ModelAddressCredentialMutation")]
impl Mutation {
    /// First use refuses any previous registration. Explicit registration replaces it.
    #[graphql(guard = "Authenticated")]
    async fn issue_model_address_credential(
        &self,
        ctx: &Context<'_>,
        device: ID,
        first_use: Option<bool>,
    ) -> Result<IssuedModelAddressCredential> {
        let (device_id, operator) = operator_device(ctx, &device)?;
        let now = schema_dependency::<Arc<dyn Clock>>(ctx)?.now();
        let mut tx = begin(ctx).await?;
        let first = first_use.unwrap_or(false);
        if !super::reserve_registration(&mut tx, device_id, now, first)
            .await
            .map_err(internal)?
            && first
        {
            return Err(coded(
                "Automatic registration is unavailable for this device.",
                ErrorCode::Conflict,
            ));
        }
        let value = super::issue(&mut tx, device_id, now, first)
            .await
            .map_err(internal)?
            .ok_or_else(|| coded("No such device.", ErrorCode::NotFound))?;
        credential_audit(
            ctx,
            &mut tx,
            (device_id, operator),
            (now, AuditAction::Update),
        )
        .await?;
        commit(tx).await?;
        ctx.insert_http_header("cache-control", "no-store");
        Ok(IssuedModelAddressCredential { device, value })
    }

    /// Revokes this device's model-address credential. False when there is no credential.
    #[graphql(guard = "Authenticated")]
    async fn revoke_model_address_credential(&self, ctx: &Context<'_>, device: ID) -> Result<bool> {
        let (device, operator) = operator_device(ctx, &device)?;
        let now = schema_dependency::<Arc<dyn Clock>>(ctx)?.now();
        let mut tx = begin(ctx).await?;
        let revoked = super::revoke(&mut tx, device).await.map_err(internal)?;
        if revoked {
            credential_audit(ctx, &mut tx, (device, operator), (now, AuditAction::Delete)).await?;
        }
        commit(tx).await?;
        Ok(revoked)
    }
}

fn operator_device(ctx: &Context<'_>, device: &ID) -> Result<(DeviceId, Operator)> {
    let identity = person_only(ctx)?;
    let operator = identity
        .operator()
        .filter(|one| one.actor.kind() == ActorKind::User)
        .ok_or_else(|| coded("The operator must sign in.", ErrorCode::Forbidden))?;
    let device = device
        .parse()
        .map_err(|_| coded("The device ID is invalid.", ErrorCode::Validation))?;
    Ok((device, operator.clone()))
}

async fn credential_audit(
    ctx: &Context<'_>,
    conn: &mut PgConnection,
    (device, operator): (DeviceId, Operator),
    (now, action): (DateTime<Utc>, AuditAction),
) -> Result<()> {
    events::audit(conn, now, NewAudit {
        operator,
        action,
        target: AuditTarget::Device(device),
        client: client(ctx),
        change: json!({"model_address_credential": if action == AuditAction::Delete { "revoked" } else { "issued" }}),
    }).await.map_err(internal)?;
    Ok(())
}
