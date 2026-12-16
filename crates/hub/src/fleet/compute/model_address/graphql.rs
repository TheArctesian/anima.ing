//! The isolated GraphQL schema for a device-bound model address.

use std::{net::Ipv4Addr, sync::Arc};

use async_graphql::{Context, EmptySubscription, Object, Pos, Request, Response, Result, Schema};
use chrono::{DateTime, Utc};
use serde_json::json;
use sqlx::PgPool;

use super::{Bound, catalog, route, stop, usage};
use crate::{
    api_errors::{ErrorCode, begin, coded, commit, internal, pool, schema_dependency},
    clock::Clock,
    fleet::{
        compute::model_key,
        credentials::{Secret, Vault},
        events::{self, AuditAction, AuditTarget, Bus, ClientAddr, NewAudit, Operator, Trail},
    },
};

pub(super) async fn models(ctx: &Context<'_>) -> Result<Vec<catalog::ModelAddressModel>> {
    let now = schema_dependency::<Arc<dyn Clock>>(ctx)?.now();
    catalog::list(pool(ctx)?, now).await.map_err(internal)
}

pub(super) fn client(ctx: &Context<'_>) -> ClientAddr {
    ctx.data_opt::<ClientAddr>()
        .copied()
        .unwrap_or(ClientAddr(Ipv4Addr::UNSPECIFIED.into()))
}

pub struct RuntimeQuery;
pub struct RuntimeMutation;

pub(crate) type RuntimeSchema = Schema<RuntimeQuery, RuntimeMutation, EmptySubscription>;

pub(crate) fn runtime_schema(
    db: PgPool,
    clock: Arc<dyn Clock>,
    vault: Vault,
    (bus, feed): (Bus, crate::fleet::metrics::Feed),
) -> RuntimeSchema {
    Schema::build(RuntimeQuery, RuntimeMutation, EmptySubscription)
        .data(db)
        .data(clock)
        .data(vault)
        .data(bus)
        .data(feed)
        .data(stop::Waiters::default())
        .disable_introspection()
        .limit_depth(12)
        .limit_complexity(80)
        .finish()
}

pub(crate) async fn execute(
    schema: &RuntimeSchema,
    db: &PgPool,
    (client, encoded): (Option<ClientAddr>, &str),
    request: Request,
) -> Response {
    let auth = super::authenticate(db, encoded).await;
    let bound = match auth {
        Ok(Some(bound)) => bound,
        Ok(None) => {
            return Response::from_errors(vec![
                invalid_credential().into_server_error(Pos::default()),
            ]);
        }
        Err(error) => {
            let error = internal(error).into_server_error(Pos::default());
            events::process_log::log_failure(&error);
            return Response::from_errors(vec![error]);
        }
    };
    let request = if let Some(client) = client {
        request.data(client)
    } else {
        request
    };
    schema.execute(request.data(bound)).await
}

fn invalid_credential() -> async_graphql::Error {
    coded(
        "The model address credential is invalid.",
        ErrorCode::Unauthenticated,
    )
}

/// The key for callers of the address, which lives only in memory at the listener.
pub struct ModelAddressKey {
    version: i32,
    value: Secret,
    previous_ends_at: Option<DateTime<Utc>>,
}

#[Object]
impl ModelAddressKey {
    async fn version(&self) -> i32 {
        self.version
    }

    #[expect(
        clippy::unused_async,
        clippy::unused_async_trait_impl,
        reason = "async-graphql requires async field resolvers"
    )]
    async fn value(&self) -> Result<&str> {
        std::str::from_utf8(self.value.expose()).map_err(internal)
    }

    async fn previous_ends_at(&self) -> Option<DateTime<Utc>> {
        self.previous_ends_at
    }
}

#[Object]
impl RuntimeQuery {
    async fn model_address_key(&self, ctx: &Context<'_>) -> Result<ModelAddressKey> {
        let bound = schema_dependency::<Bound>(ctx)?;
        let now = schema_dependency::<Arc<dyn Clock>>(ctx)?.now();
        let mut tx = begin(ctx).await?;
        if !bound.lock(&mut tx).await.map_err(internal)? {
            return Err(invalid_credential());
        }
        let vault = schema_dependency::<Vault>(ctx)?;
        let trail = Trail::new(
            schema_dependency::<Bus>(ctx)?,
            (Operator::hub(), client(ctx)),
            now,
        );
        let (key, previous_ends_at, target) = model_key::for_model_address(&mut tx, vault, &trail)
            .await
            .map_err(internal)?;
        bound
            .mark_fetched(&mut tx, key.version, now)
            .await
            .map_err(internal)?;
        events::audit(
            &mut tx,
            now,
            NewAudit {
                operator: Operator::hub(),
                action: AuditAction::Fetch,
                target: AuditTarget::OperationalKey(target),
                client: client(ctx),
                change: json!({"device_id": bound.device, "version": key.version}),
            },
        )
        .await
        .map_err(internal)?;
        commit(tx).await?;
        Ok(ModelAddressKey {
            version: key.version,
            value: key.value,
            previous_ends_at,
        })
    }

    async fn model_address_models(
        &self,
        ctx: &Context<'_>,
    ) -> Result<Vec<catalog::ModelAddressModel>> {
        models(ctx).await
    }
}

#[Object]
impl RuntimeMutation {
    #[expect(
        clippy::too_many_arguments,
        reason = "the private wire separates the optional job and waiter for legacy callers"
    )]
    async fn stop_model_load(
        &self,
        ctx: &Context<'_>,
        copy: async_graphql::ID,
        load_job: Option<async_graphql::ID>,
        waiter: Option<async_graphql::ID>,
    ) -> Result<bool> {
        let bound = schema_dependency::<Bound>(ctx)?;
        let now = schema_dependency::<Arc<dyn Clock>>(ctx)?.now();
        let mut tx = begin(ctx).await?;
        if !bound.lock(&mut tx).await.map_err(internal)? {
            return Err(invalid_credential());
        }
        if let (Ok(copy), Some(job), Some(caller)) = (
            copy.parse(),
            load_job.and_then(|v| v.parse().ok()),
            waiter.and_then(|v| v.parse().ok()),
        ) {
            stop::request(
                &mut tx,
                (bound, client(ctx), now),
                (copy, job),
                (schema_dependency::<stop::Waiters>(ctx)?, caller),
            )
            .await
            .map_err(internal)?;
        }
        commit(tx).await?;
        Ok(true)
    }

    async fn report_model_use(
        &self,
        ctx: &Context<'_>,
        records: Vec<usage::ModelUseInput>,
        dropped: Option<i32>,
    ) -> Result<bool> {
        let bound = schema_dependency::<Bound>(ctx)?;
        let now = schema_dependency::<Arc<dyn Clock>>(ctx)?.now();
        let mut tx = begin(ctx).await?;
        if !bound.lock(&mut tx).await.map_err(internal)? {
            return Err(invalid_credential());
        }
        usage::append(
            &mut tx,
            bound.device,
            (records, dropped.unwrap_or_default()),
            (now, schema_dependency::<crate::fleet::metrics::Feed>(ctx)?),
        )
        .await
        .map_err(usage_error)?;
        commit(tx).await?;
        Ok(true)
    }

    #[expect(
        clippy::too_many_arguments,
        reason = "the runtime GraphQL wire names the route arguments"
    )]
    async fn route_model_request(
        &self,
        ctx: &Context<'_>,
        model: String,
        node: Option<String>,
        wait: i32,
        refresh: Option<bool>,
        waiter: Option<async_graphql::ID>,
    ) -> Result<route::ModelAddressRoute> {
        let bound = schema_dependency::<Bound>(ctx)?;
        let now = schema_dependency::<Arc<dyn Clock>>(ctx)?.now();
        route::route(
            pool(ctx)?,
            (
                bound,
                client(ctx),
                schema_dependency::<stop::Waiters>(ctx)?,
                waiter.and_then(|id| id.parse().ok()),
            ),
            (&model, node.as_deref(), wait, refresh.unwrap_or(false)),
            now,
        )
        .await
        .map_err(internal)
    }
}

fn usage_error(error: usage::Error) -> async_graphql::Error {
    if matches!(error, usage::Error::Database(_)) {
        internal(error)
    } else {
        coded(error.to_string(), ErrorCode::Validation)
    }
}
