//! An explicit human choice binds one sealed hub copy to one live, owned workspace.
//! Neither credential bytes nor a reusable download handle go through GraphQL.
use super::{Active, DeviceId, Event, Provider, authorized, read, refused};
use crate::{
    api_errors::schema_dependency,
    fleet::access::{TokenKind, person_only},
};
use async_graphql::{Context, Result};
use std::sync::Arc;
use std::time::Duration;

pub(super) fn selection<'a>(
    ctx: &Context<'_>,
    value: &'a str,
    target: DeviceId,
) -> Result<(&'a str, Option<DeviceId>)> {
    let Some((provider, from)) = value.split_once("-shared:") else {
        return Ok((value, None));
    };
    // The enclosing subscription already checks for a human actor, not an agent.
    let source: DeviceId = from.parse().map_err(|_| refused())?;
    if source == target
        || !matches!(provider, "codex" | "claude")
        || !matches!(
            person_only(ctx)?.kind(),
            TokenKind::Login | TokenKind::Browser
        )
    {
        return Err(refused());
    }
    Ok((provider, Some(source)))
}

pub(super) async fn authorize(
    ctx: &Context<'_>,
    active: &mut Active,
    source: DeviceId,
) -> Result<()> {
    let ready = tokio::time::timeout(Duration::from_secs(15), read(active))
        .await
        .map_err(|_| refused())??
        .ok_or_else(refused)?;
    if !matches!(
        serde_json::from_slice::<Event>(&ready),
        Ok(Event::SharedReady)
    ) {
        return Err(refused());
    }
    let now = active.clock.now();
    if now >= active.login.expires_at
        || !authorized(&active.pool, active.device, &active.login, now).await
    {
        return Err(refused());
    }
    let sender = schema_dependency::<Arc<dyn WorkspaceSignIn>>(ctx)?;
    tokio::time::timeout(
        Duration::from_secs(5),
        sender.send(ctx, (source, active.login.provider), &mut active.writing),
    )
    .await
    .map_err(|_| refused())?
    .map_err(|()| refused())
}

/// The workspace owner supplies an authorized, live pipe. Only the provider
/// store can open a permitted copy and write it directly to that pipe.
#[async_trait::async_trait]
pub(crate) trait WorkspaceSignIn: Send + Sync {
    async fn send(
        &self,
        ctx: &Context<'_>,
        selection: (DeviceId, Provider),
        writing: &mut tokio::io::WriteHalf<super::targets::Reached>,
    ) -> std::result::Result<(), ()>;
}
