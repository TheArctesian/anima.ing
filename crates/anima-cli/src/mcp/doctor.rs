//! A bounded self-check of the installed MCP server, not proof of an agent connection (MI7).

use std::path::Path;
use std::process::Stdio;
use std::time::Duration;

use serde::Serialize;
use tokio::process::Command;

use crate::failure::Failure;
use crate::invocation::Invocation;
use crate::output::Table;

mod protocol;

#[derive(Clone, Debug, Serialize)]
#[serde(tag = "state", rename_all = "snake_case")]
pub enum Report {
    Ready { tools: usize },
    SignedOut,
    Unavailable,
    Failed,
    InvalidProtocol,
    TimedOut,
}

impl Report {
    #[must_use]
    pub const fn message(&self) -> &'static str {
        match self {
            Self::Ready { .. } => {
                "MCP initialized and listed its tools with a reduced environment. This does not confirm that a coding agent connected."
            }
            Self::SignedOut => {
                "MCP could not sign in. Open Anima.ing and sign in, or run anima auth login on this computer, then check again."
            }
            Self::Unavailable => {
                "The hub or key store is unavailable. Check the hub connection, unlock the desktop key store, then check again."
            }
            Self::Failed => {
                "MCP could not start. Run anima mcp in a terminal on this computer to see the cause."
            }
            Self::InvalidProtocol => {
                "The installed command did not complete the MCP protocol. Update the command line tool, then check again."
            }
            Self::TimedOut => {
                "The MCP connection check timed out. Check the hub and key store, then try again."
            }
        }
    }
}

/// Tests the installed command with the context and stored login, without inherited desktop
/// bus variables or a token override. No tool is called and no child output is returned.
pub async fn check(program: &Path, origin: Option<&str>) -> Report {
    let mut command = Command::new(program);
    command.env_clear();
    for name in [
        "HOME",
        "USER",
        "PATH",
        "XDG_CONFIG_HOME",
        "ANIMA_TOKEN_STORE",
        "ANIMA_HUB",
        "LOCALAPPDATA",
        "APPDATA",
        "SystemRoot",
        "WINDIR",
        "TEMP",
        "TMP",
    ] {
        if let Some(value) = std::env::var_os(name) {
            command.env(name, value);
        }
    }
    command.args(["--no-input", "mcp"]);
    if let Some(origin) = origin {
        command.args(["--hub", origin]);
    }
    probe(command, Duration::from_secs(15)).await
}

async fn probe(mut command: Command, deadline: Duration) -> Report {
    let Ok(mut child) = command
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .kill_on_drop(true)
        .spawn()
    else {
        return Report::Failed;
    };
    let result = tokio::time::timeout(deadline, protocol::exchange(&mut child)).await;
    let report = match result {
        Ok(report) => report,
        Err(_) => Report::TimedOut,
    };
    // Reap the direct child even after a bad response; its kill-on-drop guard covers cancellation.
    if child.id().is_some() && child.kill().await.is_err() {
        return Report::Failed;
    }
    report
}

/// Run the command-line diagnostic.
///
/// # Errors
/// Returns the configuration or output error, or an unavailable status when the check fails.
pub async fn run(invocation: &Invocation) -> Result<(), Failure> {
    let program = std::env::current_exe().map_err(|_| Failure::NotDelivered {
        message: "The path of the installed anima is not known.".to_owned(),
    })?;
    let report = check(&program, Some(&invocation.origin()?.as_text())).await;
    invocation.output.data(&report, |report| {
        let mut table = Table::new(vec!["MCP CONNECTION CHECK"]);
        table.row(vec![report.message().into()]);
        table
    })?;
    if matches!(report, Report::Ready { .. }) {
        Ok(())
    } else {
        Err(Failure::Ended {
            message: report.message().to_owned(),
            status: crate::failure::exit::UNAVAILABLE,
        })
    }
}

#[cfg(all(test, unix))]
mod tests;
