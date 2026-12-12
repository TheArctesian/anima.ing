//! The K1 API key types and the work behind `apiKeys`, `createApiKey` and `revokeApiKey`. The
//! root fields themselves are in `access::graphql`. The backstop refuses API keys before any
//! resolver runs (D-23, WP-43 A-6).
#![expect(
    clippy::unused_async_trait_impl,
    reason = "the async-graphql Enum derive generates async trait impls"
)]

mod issuer;

use issuer::{scoped_issuer, threshold_issuer, threshold_profile, validate_scope_deadlines};

use async_graphql::{
    Context, Enum, Error as GraphQlError, ErrorExtensions as _, ID, InputObject, Object, Result,
    value,
};
use chrono::{DateTime, Utc};

use std::sync::Arc;

use super::{
    ApiKey, Created, Error, InstallationScopes, Wanted, configuration, create, device_threshold,
    history, list, revoke,
};
use crate::{
    api_errors::{
        ErrorCode, FieldError, begin, coded, commit, internal, invalid, pool, schema_dependency,
    },
    clock::Clock,
    fleet::{
        access::{Error as AccessError, MadeFor, Permission, Scope, guard::operator_only, login},
        events::Trail,
    },
    ids::ApiKeyId,
};

/// K1 `TokenScope`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Enum)]
pub enum TokenScope {
    Read,
    Write,
}

impl From<TokenScope> for Scope {
    fn from(scope: TokenScope) -> Self {
        match scope {
            TokenScope::Read => Self::Read,
            TokenScope::Write => Self::Write,
        }
    }
}

/// The K1 scope of an API key: `read` or `write`, never `builder`. The builder scope has no
/// `TokenScope` and is never shown as `write` (D-23, R-107); `ApiKey::from_row` refuses it too.
fn token_scope(scope: Scope) -> Result<TokenScope> {
    match scope {
        Scope::Read => Ok(TokenScope::Read),
        Scope::Write => Ok(TokenScope::Write),
        Scope::Builder => Err(to_graphql(Error::Unreadable)),
    }
}

#[Object]
impl ApiKey {
    async fn id(&self) -> ID {
        ID(self.id.to_string())
    }

    /// 1..64 characters, unique.
    async fn name(&self) -> &str {
        &self.name
    }

    #[expect(
        clippy::unused_async,
        reason = "async-graphql resolvers must be async; this one can fail"
    )]
    async fn scope(&self) -> Result<TokenScope> {
        token_scope(self.scope)
    }

    /// Who the key is for: a script the operator runs, or an AI agent. It never changes, and
    /// the hub records each request with an agent key as Agent (LOG-015, LOG-017).
    async fn made_for(&self) -> MadeFor {
        self.made_for
    }

    /// What the key may do beyond its scope. It never changes (R-335).
    async fn permissions(&self) -> &[Permission] {
        &self.permissions
    }

    /// The first 12 characters of the secret, so the operator can tell keys apart.
    async fn prefix(&self) -> &str {
        &self.prefix
    }

    async fn expires_at(&self) -> DateTime<Utc> {
        self.expires_at
    }

    async fn created_at(&self) -> DateTime<Utc> {
        self.created_at
    }

    async fn last_used_at(&self) -> Option<DateTime<Utc>> {
        self.last_used_at
    }

    /// Original application and device scopes granted to this key (H82).
    async fn application_history(
        &self,
        ctx: &Context<'_>,
    ) -> Result<Vec<history::ApplicationHistoryScope>> {
        if !self.permissions.contains(&Permission::ApplicationHistory) {
            return Ok(Vec::new());
        }
        let owner = operator_only(ctx, "apiKeys")?
            .operator()
            .ok_or_else(|| AccessError::Unauthenticated.into_graphql())?
            .id;
        history::scopes(pool(ctx)?, (self.id, owner))
            .await
            .map_err(to_graphql)
    }

    /// Original application configuration scopes granted to this key (H89).
    async fn application_configuration(
        &self,
        ctx: &Context<'_>,
    ) -> Result<Vec<configuration::ApplicationConfigurationScope>> {
        if !self
            .permissions
            .contains(&Permission::ApplicationConfiguration)
        {
            return Ok(Vec::new());
        }
        let owner = operator_only(ctx, "apiKeys")?
            .operator()
            .ok_or_else(|| AccessError::Unauthenticated.into_graphql())?
            .id;
        configuration::scopes(pool(ctx)?, (self.id, owner))
            .await
            .map_err(to_graphql)
    }
}

/// K1 `ApiKeyCreated`. No `Debug`: it holds the secret.
pub struct ApiKeyCreated(Created);

#[Object]
impl ApiKeyCreated {
    async fn key(&self) -> &ApiKey {
        &self.0.key
    }

    /// Shown once. The hub keeps only its SHA-256 (INT-003, P3-004).
    async fn secret(&self) -> &str {
        &self.0.secret
    }
}

/// K1 `ApiKeyInput`.
#[derive(InputObject)]
pub struct ApiKeyInput {
    name: String,
    scope: TokenScope,
    /// Required; it cannot change later (LOG-015).
    made_for: MadeFor,
    /// What the key may do beyond its scope; none when left out. Only a login or browser
    /// token grants one, and only to a key with the scope `WRITE` (R-335).
    #[graphql(default)]
    permissions: Vec<Permission>,
    /// Exact verified applications and machines for an opted-in agent key (H82).
    application_history: Option<Vec<history::ApplicationHistoryScopeInput>>,
    application_configuration: Option<Vec<configuration::ApplicationConfigurationScopeInput>>,
    /// One exact disposable device and expiry for an opted-in H125 agent key.
    device_threshold_scope: Option<device_threshold::DeviceThresholdScopeInput>,
    /// Required; at most one year from now (D-23).
    expires_at: DateTime<Utc>,
}

/// `apiKeys`: the signed-in operator's keys.
pub(in crate::fleet::access) async fn api_keys(ctx: &Context<'_>) -> Result<Vec<ApiKey>> {
    let identity = operator_only(ctx, "apiKeys")?;
    let operator = identity
        .operator()
        .ok_or_else(|| AccessError::Unauthenticated.into_graphql())?;
    list(pool(ctx)?, operator.id).await.map_err(to_graphql)
}

/// `createApiKey`: stores the key with its audit entry and event, and shows its secret once.
pub(in crate::fleet::access) async fn create_api_key(
    ctx: &Context<'_>,
    input: ApiKeyInput,
) -> Result<ApiKeyCreated> {
    let identity = operator_only(ctx, "createApiKey")?;
    issuer::require_permission_issuer(identity.kind(), &input.permissions)?;
    let wanted = Wanted {
        name: input.name,
        scope: input.scope.into(),
        made_for: input.made_for,
        permissions: input.permissions,
        expires_at: input.expires_at,
    };
    let history = history::checked(&wanted, input.application_history).map_err(to_graphql)?;
    let configuration =
        configuration::checked(&wanted, input.application_configuration).map_err(to_graphql)?;
    let threshold =
        device_threshold::checked(&wanted, input.device_threshold_scope).map_err(to_graphql)?;
    let trail = Trail::from_context(ctx)?;
    let bytes = login::random().map_err(AccessError::into_graphql)?;
    let clock = schema_dependency::<Arc<dyn Clock>>(ctx)?.as_ref();
    let mut tx = begin(ctx).await?;
    let issuer = (identity.hosting_requester(), trail.operator());
    let scopes = (history.as_slice(), configuration.as_slice());
    let issuer_until = scoped_issuer(&mut tx, issuer, scopes, clock).await?;
    let threshold_issuer_until =
        threshold_issuer(&mut tx, issuer, (threshold.as_ref(), issuer_until), clock).await?;
    let threshold_binding = threshold_profile(ctx, &mut tx, threshold.as_ref()).await?;
    let threshold = threshold.zip(threshold_binding);
    let created = create(
        &mut tx,
        trail,
        (&wanted, bytes),
        (
            InstallationScopes {
                history: &history,
                configuration: &configuration,
                issuer_until,
            },
            clock,
        ),
    )
    .await
    .map_err(to_graphql)?;
    if let Some((ref grant, ref binding)) = threshold {
        grant
            .insert(&mut tx, (created.key.id, issuer.1, binding.generation))
            .await
            .map_err(to_graphql)?;
    }
    validate_scope_deadlines(&mut tx, issuer, scopes, (clock, wanted.expires_at)).await?;
    issuer::validate_threshold_deadline(
        threshold,
        clock,
        wanted.expires_at,
        threshold_issuer_until,
    )?;
    commit(tx).await?;
    Ok(ApiKeyCreated(created))
}

/// `revokeApiKey`: deletes the key with its audit entry and event; it stops at once.
pub(in crate::fleet::access) async fn revoke_api_key(ctx: &Context<'_>, id: ID) -> Result<ID> {
    operator_only(ctx, "revokeApiKey")?;
    let key: ApiKeyId = id
        .parse()
        .map_err(|_| invalid(&[FieldError::new("id", "That id is not valid.")]))?;
    let trail = Trail::from_context(ctx)?;
    let mut tx = begin(ctx).await?;
    revoke(&mut tx, trail, key).await.map_err(to_graphql)?;
    commit(tx).await?;
    Ok(id)
}

/// The GraphQL error with its `extensions.code` (K7). A taken name is a `CONFLICT` that names
/// the field; a hub failure shows no detail.
fn to_graphql(error: Error) -> GraphQlError {
    match error {
        Error::Invalid(fields) => invalid(&fields),
        Error::NameTaken => {
            let message = error.to_string();
            coded(message.clone(), ErrorCode::Conflict).extend_with(|_, extensions| {
                extensions.set("fields", value!([{ "field": "name", "message": message }]));
            })
        }
        Error::NotFound => coded(error.to_string(), ErrorCode::NotFound),
        Error::Unreadable | Error::Database(_) | Error::Trail(_) => internal(error),
    }
}
