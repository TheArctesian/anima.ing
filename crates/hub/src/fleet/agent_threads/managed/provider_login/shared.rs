//! An explicit human choice binds one permitted sign-in to one live, owned workspace.
//! Neither credential bytes nor a reusable download handle go through GraphQL.
use super::{Active, DeviceId, Event, Provider, authorized, read, refused};
use crate::{
    api_errors::schema_dependency,
    fleet::access::{TokenKind, person_only},
};
use async_graphql::{Context, Result};
use std::sync::Arc;
use tokio::io::AsyncWriteExt;

#[derive(Clone, Copy)]
pub(crate) enum SignInSource {
    Stored(DeviceId),
    Live(DeviceId),
}

use std::time::Duration;

pub(super) fn selection<'a>(
    ctx: &Context<'_>,
    value: &'a str,
    target: DeviceId,
) -> Result<(&'a str, Option<SignInSource>)> {
    let (provider, from, live) = if let Some((program, device)) = value.split_once("-direct:") {
        (program, device, true)
    } else if let Some((program, device)) = value.split_once("-shared:") {
        (program, device, false)
    } else {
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
    Ok((
        provider,
        Some(if live {
            SignInSource::Live(source)
        } else {
            SignInSource::Stored(source)
        }),
    ))
}

pub(super) async fn authorize(
    ctx: &Context<'_>,
    active: &mut Active,
    source: SignInSource,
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
        Duration::from_secs(25),
        sender.send(
            ctx,
            (source, active.login.provider),
            Delivery(active, source),
        ),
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
        selection: (SignInSource, Provider),
        delivery: Delivery<'_>,
    ) -> std::result::Result<(), ()>;
}

/// A single live destination. Revalidate after waiting for the source.
pub(crate) struct Delivery<'a>(&'a mut Active, SignInSource);

impl Delivery<'_> {
    pub(crate) async fn write(self, bytes: &[u8]) -> std::result::Result<(), ()> {
        let active = self.0;
        let now = active.clock.now();
        if bytes.is_empty()
            || bytes.len() > daemon_core::wire::MAX_SIGN_IN_BYTES
            || now >= active.login.expires_at
            || !authorized(&active.pool, active.device, &active.login, now).await
        {
            return Err(());
        }
        let (SignInSource::Stored(source) | SignInSource::Live(source)) = self.1;
        super::grants::reserve(active, source).await?;
        let size = u32::try_from(bytes.len()).map_err(|_| ())?;
        active.writing.write_u32(size).await.map_err(|_| ())?;
        active.writing.write_all(bytes).await.map_err(|_| ())?;
        active.writing.flush().await.map_err(|_| ())
    }
}
