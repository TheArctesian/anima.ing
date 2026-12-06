use std::{num::NonZeroU32, sync::Arc};

use async_graphql::{Context, ID, Result};
use sqlx::PgConnection;
use uuid::Uuid;

use super::{Access, Binding, relay::Scope, route::node_deadline_in};
use crate::{
    api_errors::{ErrorCode, begin, coded, commit, internal, schema_dependency},
    clock::Clock,
    fleet::{
        access::{Identity, Permission, TokenKind, lease_token_is_active},
        device_leases::{self, Caller, Error, Holder, Kind, LeaseScope, View},
        events::ClientAddr,
        sessions::{Live, Ticket},
    },
};

pub(in crate::fleet::sessions) async fn open(
    ctx: &Context<'_>,
    id: &ID,
    generation: i32,
) -> Result<Ticket> {
    let identity = schema_dependency::<Identity>(ctx)?;
    let clock = schema_dependency::<Arc<dyn Clock>>(ctx)?;
    let live = schema_dependency::<Live>(ctx)?;
    let scope = LeaseScope {
        lease: id.parse().map_err(|_| error(Error::Validation))?,
        generation,
    };
    let generation = u32::try_from(generation)
        .ok()
        .and_then(NonZeroU32::new)
        .ok_or_else(|| error(Error::Validation))?;
    let caller = holder(identity)?;
    let account = caller.holder().account;
    let mut transaction = begin(ctx).await?;
    let ready = ready(
        &mut transaction,
        &caller,
        scope,
        (identity.kind(), clock.as_ref()),
    )
    .await?;
    let node = ready.node.ok_or_else(unavailable)?;
    let relay = Scope {
        account,
        lease: scope.lease,
        generation,
        node,
    };
    let deadline = node_deadline_in(&mut transaction, relay, clock.as_ref())
        .await
        .map_err(|_| unavailable())?;
    commit(transaction).await?;
    if !live.device_screen_streams().contains(relay) {
        return Err(unavailable());
    }
    let binding = Binding {
        account,
        token: identity.token_id(),
        token_kind: identity.kind(),
        lease: scope.lease,
        generation,
        node,
        access: if caller.is_operator() {
            Access::Operator
        } else {
            Access::Holder
        },
        client: *schema_dependency::<ClientAddr>(ctx)?,
    };
    let expiry = identity
        .expires_at()
        .map_or(deadline, |bound| bound.min(deadline));
    live.device_screens()
        .issue(binding, clock.now(), expiry)
        .map(|ticket| ticket.into_ticket(Uuid::now_v7().into()))
        .map_err(|_| unavailable())
}

fn holder(identity: &Identity) -> Result<Caller> {
    let account = identity
        .operator()
        .ok_or_else(|| error(Error::Forbidden))?
        .id;
    let stored = Holder {
        account,
        token: identity.token_id(),
        kind: Caller::kind(identity.kind()).map_err(error)?,
        name: None,
    };
    Caller::authenticated(
        stored,
        identity.scope(),
        identity.permissions().contains(&Permission::DeviceLease),
    )
    .map_err(error)
}

async fn ready(
    connection: &mut PgConnection,
    caller: &Caller,
    scope: LeaseScope,
    (kind, clock): (TokenKind, &dyn Clock),
) -> Result<View> {
    let holder = caller.holder();
    device_leases::lock_in(connection, holder.account)
        .await
        .map_err(internal)?;
    let active = lease_token_is_active(connection, (holder.account, holder.token, kind), clock)
        .await
        .map_err(internal)?;
    if !active {
        return Err(error(Error::Forbidden));
    }
    let view = device_leases::edit_in(connection, holder.account, |book| {
        book.ready(caller, scope, clock.now())
    })
    .await
    .map_err(internal)?
    .map_err(error)?;
    if view.kind == Kind::TestPhone {
        return Err(unavailable());
    }
    Ok(view)
}

fn unavailable() -> async_graphql::Error {
    coded(
        "The leased device screen is not available. Try again.",
        ErrorCode::Unavailable,
    )
}

fn error(reason: Error) -> async_graphql::Error {
    let code = match reason {
        Error::Forbidden => ErrorCode::Forbidden,
        Error::NotFound => ErrorCode::NotFound,
        Error::Validation => ErrorCode::Validation,
        Error::Conflict => ErrorCode::Conflict,
    };
    coded(reason.to_string(), code)
}
