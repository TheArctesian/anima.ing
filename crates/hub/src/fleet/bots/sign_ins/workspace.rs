use super::super::{
    accounts::{self, State},
    model::Program,
    runner, sign_ins,
};
use crate::{
    api_errors::schema_dependency,
    fleet::{
        agent_threads::managed::provider_login::{Delivery, SignInSource, WorkspaceSignIn},
        credentials::Vault,
    },
    ids::DeviceId,
};
use agent_threads::managed::provider_login::Provider;
use async_graphql::Context;
use daemon_core::wire::{SignInCopySwitch, SignInState};

use super::requests::{Answer, CopyRequests, LIFE};
use std::sync::Arc;
use tokio::time::Instant;

struct Sender;
pub(crate) fn sender() -> Arc<dyn WorkspaceSignIn> {
    Arc::new(Sender)
}

#[async_trait::async_trait]
impl WorkspaceSignIn for Sender {
    async fn send(
        &self,
        ctx: &Context<'_>,
        (choice, provider): (SignInSource, Provider),
        delivery: Delivery<'_>,
    ) -> Result<(), ()> {
        let pool = crate::api_errors::pool(ctx).map_err(|_| ())?;
        let program = match provider {
            Provider::Claude => Program::ClaudeCode,
            Provider::Codex => Program::Codex,
        };
        let source = match choice {
            SignInSource::Live(id) | SignInSource::Stored(id) => id,
        };
        permitted(pool, source, program).await?;
        if matches!(choice, SignInSource::Live(_)) {
            let book = schema_dependency::<CopyRequests>(ctx).map_err(|_| ())?;
            let now = Instant::now();
            let mut waiting = book
                .ask((source, program), uuid::Uuid::new_v4(), now)
                .map_err(|_| ())?;
            let Ok(Ok(Answer::Sent(bytes))) =
                tokio::time::timeout_at(now + LIFE, &mut waiting.answer).await
            else {
                return Err(());
            };
            permitted(pool, source, program).await?;
            return delivery.write(bytes.expose()).await;
        }
        let selected = accounts::list(pool, Some(program))
            .await
            .map_err(|_| ())?
            .into_iter()
            .filter(|used| used.account.device == Some(source))
            .map(|used| used.account)
            .filter(|account| !matches!(account.state, State::NeedsSignIn(_)))
            .collect::<Vec<_>>();
        // Two working copies from one computer are two accounts of the person, and nothing says which one.
        let [selected] = selected.as_slice() else {
            return Err(());
        };
        let vault = schema_dependency::<Vault>(ctx).map_err(|_| ())?;
        let copy = runner::start_sign_in(pool, vault, (program, Some(selected.id)))
            .await
            .map_err(|_| ())?;
        permitted(pool, source, program).await?;
        // The value is still the one of `source`: no new sign-in took its place since the list.
        let mut conn = pool.acquire().await.map_err(|_| ())?;
        let now = accounts::used(&mut conn, selected.id)
            .await
            .map_err(|_| ())?;
        if now.account.device != Some(source) || now.account.signed_in_at != selected.signed_in_at {
            return Err(());
        }
        delivery.write(copy.bytes.expose()).await
    }
}

async fn permitted(pool: &sqlx::PgPool, source: DeviceId, program: Program) -> Result<(), ()> {
    let sources = sign_ins::sources::sources(pool, Some(program))
        .await
        .map_err(|_| ())?;
    if !sources.iter().any(|s| {
        s.device == source
            && s.program == program
            && s.state == SignInState::SignedIn
            && s.copy == SignInCopySwitch::Permitted
    }) {
        return Err(());
    }
    Ok(())
}

#[cfg(all(test, unix))]
mod tests;
