use super::super::{model::Program, runner, sign_ins};
use crate::{
    api_errors::schema_dependency,
    fleet::{
        agent_threads::managed::provider_login::WorkspaceSignIn, credentials::Vault,
        targets::Reached,
    },
    ids::DeviceId,
};
use agent_threads::managed::provider_login::Provider;
use async_graphql::Context;
use daemon_core::wire::{SignInCopySwitch, SignInState};

use std::sync::Arc;
use tokio::io::{AsyncWriteExt, WriteHalf};

struct Sender;
pub(crate) fn sender() -> Arc<dyn WorkspaceSignIn> {
    Arc::new(Sender)
}

#[async_trait::async_trait]
impl WorkspaceSignIn for Sender {
    async fn send(
        &self,
        ctx: &Context<'_>,
        (source, provider): (DeviceId, Provider),
        writing: &mut WriteHalf<Reached>,
    ) -> Result<(), ()> {
        let pool = crate::api_errors::pool(ctx).map_err(|_| ())?;
        let program = match provider {
            Provider::Claude => Program::ClaudeCode,
            Provider::Codex => Program::Codex,
        };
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
        let selected = sign_ins::list(pool)
            .await
            .map_err(|_| ())?
            .into_iter()
            .find(|s| s.program == program && s.device == source)
            .ok_or(())?;
        let vault = schema_dependency::<Vault>(ctx).map_err(|_| ())?;
        let copy = runner::start_sign_in(pool, vault, program)
            .await
            .map_err(|_| ())?;
        if copy.copy != selected.copy {
            return Err(());
        }
        let size = u32::try_from(copy.bytes.expose().len()).map_err(|_| ())?;
        writing.write_u32(size).await.map_err(|_| ())?;
        writing
            .write_all(copy.bytes.expose())
            .await
            .map_err(|_| ())?;
        writing.flush().await.map_err(|_| ())
    }
}

#[cfg(all(test, unix))]
mod tests;
