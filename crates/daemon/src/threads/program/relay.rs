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
    relay: Destination,
    thread: String,
    address: String,
    secret: String,
    program: upstream::Program,
    context: Option<u32>,
}

enum Destination {
    Vendor(Arc<Listener>),
    Local(anima_cli::model_address::agent::LocalAgent),
}

impl Relays {
    pub async fn open(&self, thread: &str, program: Program) -> Result<Lease, Refusal> {
        let program = match program {
            Program::ClaudeCode => upstream::Program::ClaudeCode,
            Program::Codex => upstream::Program::Codex,
            Program::Grok | Program::Copilot | Program::Opencode => {
                return Err(Refusal::RelayFailed);
            }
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
            context: None,
            relay: Destination::Vendor(Arc::clone(relay)),
            thread: thread.to_owned(),
            address,
            program,
        })
    }
}

impl Lease {
    pub fn select(&mut self, model: String, context: Option<u32>) -> bool {
        let Destination::Local(agent) = &self.relay else {
            return false;
        };
        if !agent.select(model) {
            return false;
        }
        self.context = context;
        true
    }
    pub async fn local(
        thread: &str,
        origin: &str,
        model: String,
        program: Program,
    ) -> Result<Self, Refusal> {
        let origin = anima_cli::hub::Origin::parse(origin).map_err(|_| Refusal::RelayFailed)?;
        let secret = uuid::Uuid::new_v4().simple().to_string();
        let context = anima_cli::model_address::agent::direct::context_window(&model).await;
        let (agent, port) = anima_cli::model_address::agent::LocalAgent::bind(
            origin,
            model,
            secret.clone(),
            program == Program::Codex,
        )
        .await
        .map_err(|_| Refusal::RelayFailed)?;
        Ok(Self {
            context,
            relay: Destination::Local(agent),
            thread: thread.to_owned(),
            secret,
            address: format!("http://127.0.0.1:{port}"),
            program: if program == Program::Codex {
                upstream::Program::Codex
            } else {
                upstream::Program::ClaudeCode
            },
        })
    }

    pub fn close(&self) {
        match &self.relay {
            Destination::Vendor(listener) => listener.relay.close(&self.thread),
            Destination::Local(agent) => agent.close(),
        }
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
            Program::Grok | Program::Copilot | Program::Opencode => {
                return Err(std::io::Error::new(
                    std::io::ErrorKind::Unsupported,
                    "this program does not support the local relay",
                ));
            }
            Program::ClaudeCode => {
                clear_claude_relay(&mut env);
                match &self.relay {
                    Destination::Vendor(listener) => env.push((
                        "NODE_EXTRA_CA_CERTS".to_owned(),
                        listener.certificate.path().display().to_string(),
                    )),
                    Destination::Local(_) => {
                        local_environment(&mut env, &self.secret, self.context);
                    }
                }
                env.push(("ANTHROPIC_BASE_URL".to_owned(), self.address.clone()));
            }
            Program::Codex => {
                env.retain(|(name, _)| name != "CODEX_CA_CERTIFICATE");
                if let Destination::Vendor(listener) = &self.relay {
                    env.push((
                        "CODEX_CA_CERTIFICATE".to_owned(),
                        listener.certificate.path().display().to_string(),
                    ));
                } else {
                    local_codex_environment(&mut env);
                }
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
        self.close();
    }
}

pub async fn permitted(program: Program, start: &Start<'_>, local: bool) -> Result<(), Refusal> {
    if program != Program::ClaudeCode {
        return Ok(());
    }
    let folder = std::path::PathBuf::from(start.folder);
    let env = start.env.to_vec();
    let checked = tokio::task::spawn_blocking(move || settings::permitted(&folder, &env, local));
    match tokio::time::timeout(std::time::Duration::from_secs(2), checked).await {
        Ok(Ok(true)) => Ok(()),
        _ => Err(Refusal::ProviderConflict),
    }
}

// The child sends a thread bearer to loopback. Never let login-shell proxies
// or vendor credentials participate in that request.
fn local_codex_environment(env: &mut Vec<(String, String)>) {
    env.retain(|(name, _)| {
        !name.starts_with("OPENAI_")
            && !matches!(name.as_str(), "CODEX_API_KEY" | "CODEX_ACCESS_TOKEN")
            && !matches!(
                name.to_ascii_uppercase().as_str(),
                "HTTP_PROXY" | "HTTPS_PROXY" | "ALL_PROXY" | "NO_PROXY"
            )
    });
    env.push(("NO_PROXY".into(), "127.0.0.1,localhost".into()));
}

fn clear_claude_relay(env: &mut Vec<(String, String)>) {
    env.retain(|(name, _)| {
        !matches!(
            name.as_str(),
            "ANTHROPIC_BASE_URL" | "NODE_EXTRA_CA_CERTS" | "NODE_TLS_REJECT_UNAUTHORIZED"
        )
    });
}

fn local_environment(env: &mut Vec<(String, String)>, secret: &str, context: Option<u32>) {
    env.retain(|(name, _)| {
        !name.starts_with("ANTHROPIC_")
            && !name.starts_with("CLAUDE_CODE_USE_")
            && !matches!(
                name.as_str(),
                "CLAUDE_CODE_MAX_CONTEXT_TOKENS"
                    | "CLAUDE_CODE_OAUTH_TOKEN"
                    | "CLAUDE_CODE_OAUTH_TOKEN_FILE_DESCRIPTOR"
                    | "HTTP_PROXY"
                    | "HTTPS_PROXY"
                    | "ALL_PROXY"
                    | "http_proxy"
                    | "https_proxy"
                    | "all_proxy"
            )
    });
    if let Some(tokens) = context {
        env.push(("CLAUDE_CODE_MAX_CONTEXT_TOKENS".into(), tokens.to_string()));
    }
    for (name, value) in [
        ("ANTHROPIC_AUTH_TOKEN", secret),
        ("ANTHROPIC_MODEL", "local"),
        ("CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC", "1"),
        ("NO_PROXY", "127.0.0.1,localhost"),
    ] {
        env.push((name.to_owned(), value.to_owned()));
    }
}

#[cfg(test)]
mod tests;
