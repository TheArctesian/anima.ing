//! K1 `Query.modelKey`, `Mutation.revealModelKey`, `rotateModelKey` and `revokeModelKey`
//! (model-request Section 3.1). Only the reveal answers with a value, only to the sign-in of
//! an operator, never to an API key or an AI agent; no error text and no audit entry holds it.

use std::sync::Arc;

use async_graphql::{Context, Error as GraphQlError, Object, Result, SimpleObject};
use chrono::{DateTime, Utc};

use super::{Error, ModelKey, Revealed};
use crate::{
    api_errors::{ErrorCode, begin, coded, commit, internal, pool, schema_dependency},
    clock::Clock,
    fleet::{
        access::{Authenticated, operator_only},
        credentials::{Vault, operational},
        events::{ActorKind, Trail},
    },
};

/// `ModelKey`: the active version; no value.
#[derive(SimpleObject)]
#[graphql(name = "ModelKey")]
pub struct ModelKeyView {
    version: i32,
    created_at: DateTime<Utc>,
    /// When the version before this one stops working; null when it was revoked or there is none.
    previous_ends_at: Option<DateTime<Utc>>,
}

impl From<ModelKey> for ModelKeyView {
    fn from(key: ModelKey) -> Self {
        Self {
            version: key.version,
            created_at: key.created_at,
            previous_ends_at: key.previous_ends_at,
        }
    }
}

/// `ModelKeyValue`: the one answer that holds the value. No `Debug`.
#[derive(SimpleObject)]
#[graphql(name = "ModelKeyValue")]
pub struct ModelKeyValueView {
    version: i32,
    value: String,
}

impl From<Revealed> for ModelKeyValueView {
    fn from(revealed: Revealed) -> Self {
        Self {
            version: revealed.version,
            value: String::from_utf8_lossy(revealed.value.expose()).into_owned(),
        }
    }
}

/// `CONFLICT` for a first value made at the same time by another request; `INTERNAL` for the
/// rest. No message holds a value.
fn refused(error: Error) -> GraphQlError {
    match error {
        Error::Key(operational::Error::ModelKeyNameTaken) => coded(
            "An existing operational key uses the reserved model key name.",
            ErrorCode::Conflict,
        ),
        Error::Key(operational::Error::NameTaken) => coded(
            "The model key is being made by another request. Try again.",
            ErrorCode::Conflict,
        ),
        other => internal(other),
    }
}

#[derive(Default)]
pub struct Query;

#[Object(name = "ModelKeyQuery")]
impl Query {
    /// The active version of the model key; null when it is not made yet. No value.
    #[graphql(guard = "Authenticated")]
    async fn model_key(&self, ctx: &Context<'_>) -> Result<Option<ModelKeyView>> {
        let now = schema_dependency::<Arc<dyn Clock>>(ctx)?.now();
        let key = super::show(pool(ctx)?, now).await.map_err(refused)?;
        Ok(key.map(Into::into))
    }
}

#[derive(Default)]
pub struct Mutation;

#[Object(name = "ModelKeyMutation")]
impl Mutation {
    /// The value of the model key, made first when there is none. One audit entry, with no
    /// value. Login or browser token only, never an AI agent.
    #[graphql(guard = "Authenticated")]
    async fn reveal_model_key(&self, ctx: &Context<'_>) -> Result<ModelKeyValueView> {
        let identity = operator_only(ctx, "revealModelKey")?;
        if identity
            .operator()
            .is_some_and(|operator| operator.actor.kind() == ActorKind::Agent)
        {
            return Err(coded(
                "An AI agent cannot reveal the model key.",
                ErrorCode::Forbidden,
            ));
        }
        let (vault, trail) = (schema_dependency::<Vault>(ctx)?, Trail::from_context(ctx)?);
        let mut tx = begin(ctx).await?;
        let revealed = super::reveal(&mut tx, vault, trail)
            .await
            .map_err(refused)?;
        commit(tx).await?;
        Ok(revealed.into())
    }

    /// Makes a new value; the old version stays valid for one hour. Login or browser token only.
    #[graphql(guard = "Authenticated")]
    async fn rotate_model_key(&self, ctx: &Context<'_>) -> Result<ModelKeyView> {
        operator_only(ctx, "rotateModelKey")?;
        let (vault, trail) = (schema_dependency::<Vault>(ctx)?, Trail::from_context(ctx)?);
        let mut tx = begin(ctx).await?;
        let key = super::rotate(&mut tx, vault, trail)
            .await
            .map_err(refused)?;
        commit(tx).await?;
        Ok(key.into())
    }

    /// Ends the active version at once and makes a new value, in one transaction. Login or
    /// browser token only.
    #[graphql(guard = "Authenticated")]
    async fn revoke_model_key(&self, ctx: &Context<'_>) -> Result<ModelKeyView> {
        operator_only(ctx, "revokeModelKey")?;
        let (vault, trail) = (schema_dependency::<Vault>(ctx)?, Trail::from_context(ctx)?);
        let mut tx = begin(ctx).await?;
        let key = super::revoke(&mut tx, vault, trail)
            .await
            .map_err(refused)?;
        commit(tx).await?;
        Ok(key.into())
    }
}
