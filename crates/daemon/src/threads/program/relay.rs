//! A relay lease belongs to the holder, not its daemon connection (TH118, R-400).

use std::sync::Arc;

use agent_threads::drive::Program;
use model_relay::{Relay, upstream};
use tokio::sync::OnceCell;

use super::Start;
use crate::threads::wire::Refusal;

mod certificate;
mod input;
mod settings;

/// Started lazily: ordinary threads open no TCP listener.
#[derive(Default)]
pub struct Relays(OnceCell<Arc<Listener>>);

struct Listener {
    relay: Relay,
    certificate: certificate::Certificate,
}

/// Neither debug nor serializable: the lease holds a per-thread bearer secret.
pub struct Lease {
    relay: Arc<Listener>,
    thread: String,
    address: String,
    secret: String,
    program: upstream::Program,
}

impl Relays {
    pub async fn open(&self, thread: &str, program: Program) -> Result<Lease, Refusal> {
        let program = match program {
            Program::ClaudeCode => upstream::Program::ClaudeCode,
            Program::Codex => upstream::Program::Codex,
            Program::Grok => return Err(Refusal::RelayFailed),
        };
        let relay = self
            .0
            .get_or_try_init(|| async {
                let relay = Relay::start().await.map_err(|_| Refusal::RelayFailed)?;
                let certificate = certificate::Certificate::publish(relay.certificate())
                    .map_err(|_| Refusal::RelayFailed)?;
                Ok::<_, Refusal>(Arc::new(Listener { relay, certificate }))
            })
            .await?;
        let address = relay
            .relay
            .open(thread, program)
            .map_err(|_| Refusal::RelayFailed)?;
        let secret = address
            .split('/')
            .nth(3)
            .ok_or(Refusal::RelayFailed)?
            .to_owned();
        let address = if program == upstream::Program::Codex {
            address.replacen(&format!("/{secret}"), "", 1)
        } else {
            address
        };
        Ok(Lease {
            secret,
            relay: Arc::clone(relay),
            thread: thread.to_owned(),
            address,
            program,
        })
    }
}

impl Lease {
    pub fn close(&self) {
        self.relay.relay.close(&self.thread);
    }

    /// Only the child receives the address. No personal configuration file is changed.
    pub(in crate::threads) fn launch(
        &self,
        program: Program,
        start: &Start<'_>,
        wall: Option<&super::Wall>,
    ) -> std::io::Result<tokio::process::Child> {
        self.command(program, start, wall)?.spawn()
    }

    pub(in crate::threads) fn command(
        &self,
        program: Program,
        start: &Start<'_>,
        wall: Option<&super::Wall>,
    ) -> std::io::Result<tokio::process::Command> {
        let mut args = start.args.to_vec();
        let mut env = start.env.to_vec();
        match program {
            Program::Grok => {
                return Err(std::io::Error::new(
                    std::io::ErrorKind::Unsupported,
                    "Grok does not support the local relay",
                ));
            }
            Program::ClaudeCode => {
                env.retain(|(name, _)| {
                    !matches!(
                        name.as_str(),
                        "ANTHROPIC_BASE_URL"
                            | "NODE_EXTRA_CA_CERTS"
                            | "NODE_TLS_REJECT_UNAUTHORIZED"
                    )
                });
                env.push((
                    "NODE_EXTRA_CA_CERTS".to_owned(),
                    self.relay.certificate.path().display().to_string(),
                ));
                env.push(("ANTHROPIC_BASE_URL".to_owned(), self.address.clone()));
            }
            Program::Codex => {
                env.retain(|(name, _)| name != "CODEX_CA_CERTIFICATE");
                env.push((
                    "CODEX_CA_CERTIFICATE".to_owned(),
                    self.relay.certificate.path().display().to_string(),
                ));
                // Before a thread exists, provider requests must not use the default vendor
                // endpoint. Port zero cannot host a listener; this value contains no bearer.
                args.extend([
                    "-c".to_owned(),
                    "model_provider=\"openai\"".to_owned(),
                    "-c".to_owned(),
                    "openai_base_url=\"http://127.0.0.1:0/v1\"".to_owned(),
                ]);
            }
        }
        Ok(Start {
            program: start.program,
            args: &args,
            env: &env,
            folder: start.folder,
        }
        .command(wall))
    }

    /// Programs can print their base URL in errors. Remove its secret before the outbox,
    /// runner events or disk records can receive that output.
    pub fn redact(&self, text: &str) -> String {
        let secret = &self.secret;
        if secret.is_empty() {
            text.to_owned()
        } else {
            text.replace(secret, "[relay]")
        }
    }
}

impl Drop for Lease {
    fn drop(&mut self) {
        self.relay.relay.close(&self.thread);
    }
}

pub async fn permitted(program: Program, start: &Start<'_>) -> Result<(), Refusal> {
    if program != Program::ClaudeCode {
        return Ok(());
    }
    let folder = std::path::PathBuf::from(start.folder);
    let env = start.env.to_vec();
    let checked = tokio::task::spawn_blocking(move || settings::permitted(&folder, &env));
    match tokio::time::timeout(std::time::Duration::from_secs(2), checked).await {
        Ok(Ok(true)) => Ok(()),
        _ => Err(Refusal::ProviderConflict),
    }
}
