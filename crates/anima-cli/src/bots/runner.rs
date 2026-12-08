//! `anima code runner`: the state of the runner of the hub that runs bots of Code (K12 Section 12,
//! task TH215). Any token. It shows no sign-in, path or token; the MCP tool `anima_code_runner`
//! gives the same fields.

use super::documents::{HubRunnerRead, hub_runner_read};
use crate::failure::Failure;
use crate::hub::Hub;
use crate::invocation::Invocation;
use crate::output::Table;

/// The state of the runner as the hub reports it.
pub type RunnerState = hub_runner_read::HubRunnerReadHubRunner;

/// Reads `hubRunner`.
///
/// # Errors
/// The hub's refusal or a fault of the network.
pub async fn read(hub: &Hub) -> Result<RunnerState, Failure> {
    Ok(hub
        .run::<HubRunnerRead>(hub_runner_read::Variables)
        .await?
        .hub_runner)
}

/// What a person reads in the state: why no run can start, when none can.
#[must_use]
pub fn meaning(state: &hub_runner_read::HubRunnerState) -> &'static str {
    use hub_runner_read::HubRunnerState as State;
    match state {
        State::NOT_INSTALLED => "This hub has no runner: ANIMA_RUNNER_SOCKET is empty.",
        State::DOWN => "The runner is not connected to the hub.",
        State::VERSION_MISMATCH => {
            "The runner speaks a different protocol. Update the hub and the runner together."
        }
        State::EGRESS_OPEN => {
            "The runner found its route out unrestricted and takes no run. Apply the host firewall."
        }
        State::TOO_SMALL => "The limits of the runner cannot hold a run. Give it more memory.",
        State::READY => "The runner takes runs.",
        State::Other(_) => "The hub reports a state that this command does not know. Update anima.",
    }
}

#[derive(Debug, clap::Args)]
pub struct RunnerArgs {}

impl RunnerArgs {
    /// Shows the state, the version, the slots, the programs and the limits of the runner.
    ///
    /// # Errors
    /// The hub's refusal or a missing token.
    pub async fn run(self, invocation: &Invocation) -> Result<(), Failure> {
        let hub = invocation.hub()?;
        let runner = read(&hub).await?;
        invocation.output.data(&runner, |runner| {
            let shown = serde_json::to_value(runner).unwrap_or_default();
            let text = |name: &str| match &shown[name] {
                serde_json::Value::Null => "-".to_owned(),
                serde_json::Value::String(text) => text.clone(),
                other => other.to_string(),
            };
            let mut table = Table::record();
            table.pair("State", text("state"));
            table.pair("Meaning", meaning(&runner.state));
            table.pair("Version", text("version"));
            table.pair("Egress", text("egress"));
            table.pair(
                "Slots",
                format!("{} ({} active)", runner.slots, runner.active_runs),
            );
            table.pair("Memory (MiB)", text("memoryMib"));
            table.pair("Processors", text("processors"));
            table.pair("Seen at", text("seenAt"));
            for program in &runner.programs {
                let installed = if program.installed {
                    "installed"
                } else {
                    "on demand"
                };
                let name = serde_json::to_value(&program.program).unwrap_or_default();
                table.pair(
                    &format!("Program {}", name.as_str().unwrap_or("-")),
                    format!("{} ({installed})", program.version),
                );
            }
            table
        })
    }
}
