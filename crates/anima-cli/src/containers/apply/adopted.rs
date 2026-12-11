//! Start, stop, restart or update in place a Compose project that the owner adopted at the
//! machine (task H16; K10 Section 6.4.7). Anima never changes its file.
use crate::{
    devices::get::resolve, failure::Failure, hub::Hub, invocation::Invocation, output::Table,
};

use super::super::documents::{
    AdoptedApplyStatus, QueueAdoptedApply, adopted_apply_status, queue_adopted_apply,
};

/// What an update does, said at each update (R-232, K10 Section 6.4.7).
pub const WHAT_AN_UPDATE_DOES: &str = "Anima can start, stop and update this stack. Anima starts \
this file as it is at that moment, and does not check if it changed. An update gets the newest \
images that the stack names and starts them. Anima does not check what those images do, and this \
stack runs with the rights that its file gives it.";
/// What the start does not carry (K10 Section 6.4.7).
pub const NO_SHELL: &str =
    "Anima starts this stack with no variable of your shell and with no registry login of yours.";

#[derive(Debug, clap::Subcommand)]
pub enum Command {
    /// Start, stop, restart or update a project adopted at the machine.
    Adopted(Adopted),
    /// Show the state, result and health of an adopted-project action.
    AdoptedStatus(Status),
}

impl Command {
    pub(super) async fn run(self, invocation: &Invocation) -> Result<(), Failure> {
        match self {
            Self::Adopted(args) => args.run(invocation).await,
            Self::AdoptedStatus(args) => args.run(invocation).await,
        }
    }
}

#[derive(Debug, Clone, Copy, clap::ValueEnum)]
pub enum Verb {
    /// `up -d --no-build`: start the stack from its recorded files.
    Up,
    /// Stop the containers of the stack.
    Stop,
    /// Restart the containers of the stack.
    Restart,
}

/// Anima starts the recorded files as they are at that moment and does not check if they changed.
/// `--pull` gets the newest images that the stack names and starts them; Anima does not check what
/// those images do. Anima starts the stack with no variable of your shell and no registry login of
/// yours. A login or the `anima` login token queues it, never an API key.
#[derive(Debug, clap::Args)]
pub struct Adopted {
    /// An enrolled device's ID or exact name.
    device: String,
    /// The Compose project name, as the owner adopted it at the machine.
    project: String,
    /// What to do.
    #[arg(value_enum)]
    action: Verb,
    /// With `up` only: get the newest images first (an update).
    #[arg(long)]
    pull: bool,
}

#[derive(Debug, clap::Args)]
pub struct Status {
    /// The request ID printed when the action was queued.
    id: String,
}

impl Adopted {
    /// Queue the action as the signed-in operator. Before an `up`, show what an update does and
    /// ask to confirm, or take `--yes` (K10 Section 6.4.7, CMD-024); nothing is sent when the
    /// operator declines.
    ///
    /// # Errors
    /// `--pull` without `up`, an unknown device, [`Failure::Declined`], or a refusal from the hub.
    pub async fn run(self, invocation: &Invocation) -> Result<(), Failure> {
        if self.pull && !matches!(self.action, Verb::Up) {
            return Err(Failure::Usage {
                message: "--pull is permitted only with up.".to_owned(),
                hint: None,
            });
        }
        let hub = invocation.hub()?;
        if matches!(self.action, Verb::Up) {
            invocation.output.message(WHAT_AN_UPDATE_DOES);
            invocation.output.message(NO_SHELL);
            invocation.prompter.confirm(&format!(
                "Start {} on {}{}?",
                self.project,
                self.device,
                if self.pull {
                    " with the newest images"
                } else {
                    ""
                }
            ))?;
        }
        let input = queue_adopted_apply::AdoptedApplyInput {
            device_id: resolve(&hub, &self.device).await?,
            project: self.project,
            action: match self.action {
                Verb::Up => queue_adopted_apply::AdoptedAction::UP,
                Verb::Stop => queue_adopted_apply::AdoptedAction::STOP,
                Verb::Restart => queue_adopted_apply::AdoptedAction::RESTART,
            },
            pull: self.pull,
        };
        let answer = hub
            .run::<QueueAdoptedApply>(queue_adopted_apply::Variables { input })
            .await?
            .queue_adopted_apply;
        let value = serde_json::to_value(&answer).unwrap_or_default();
        invocation.output.data(&answer, |_| record(&value))
    }
}

impl Status {
    /// Read the latest state, result and health of this action.
    ///
    /// # Errors
    /// Missing request or a refusal from the hub.
    pub async fn run(self, invocation: &Invocation) -> Result<(), Failure> {
        let answer = status(&invocation.hub()?, self.id).await?;
        let value = serde_json::to_value(&answer).unwrap_or_default();
        invocation.output.data(&answer, |_| record(&value))
    }
}

/// Read the state, result and health of an action on an adopted project.
///
/// # Errors
/// Missing request or a refusal from the hub.
pub async fn status(
    hub: &Hub,
    id: String,
) -> Result<adopted_apply_status::AdoptedApplyStatusAdoptedApply, Failure> {
    hub.run::<AdoptedApplyStatus>(adopted_apply_status::Variables { id })
        .await?
        .adopted_apply
        .ok_or_else(|| Failure::NotFound {
            message: "No action on an adopted project has that ID.".to_owned(),
            hint: None,
        })
}

/// One table for the queue answer and the status answer, which have the same fields.
fn record(value: &serde_json::Value) -> Table {
    let text = |key: &str| value[key].as_str().unwrap_or_default().to_owned();
    let mut table = Table::record();
    table.pair("Request ID", text("id"));
    table.pair("Device ID", text("deviceId"));
    table.pair("Project", text("project"));
    table.pair("Action", text("action").to_lowercase());
    table.pair(
        "Newest images",
        if value["pull"] == true { "yes" } else { "no" },
    );
    table.pair("State", text("state"));
    if let Some(reason) = value["reason"].as_str() {
        table.pair("Reason", reason);
    }
    if let Some(health) = value["health"].as_str() {
        table.pair("Health", health);
    }
    if value["reason"] == "not_adopted" {
        table.pair("Next step", "Adopt the project at the machine first.");
    }
    if value["action"] == "UP" {
        table.pair("What an update does", WHAT_AN_UPDATE_DOES);
        table.pair("Note", NO_SHELL);
    }
    table
}
