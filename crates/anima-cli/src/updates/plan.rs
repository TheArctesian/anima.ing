//! `anima update plan`: the steps that `anima update start` would keep now, read from the hub,
//! which plans them with the rule of the start (OD-W72; ROL-023, ROL-025, R-908 item 2).

use super::documents::{UpdatePlan, update_plan};
use super::status::state_words;
use crate::devices::get::resolve;
use crate::failure::Failure;
use crate::invocation::Invocation;
use crate::output::text::enum_name;
use crate::output::{Cell, Table, Tone};

type Plan = update_plan::UpdatePlanRolloutPlan;

#[derive(Debug, clap::Args)]
pub struct PlanArgs {
    /// The version of a release that the hub holds, such as 0.9.0.
    #[arg(value_name = "VERSION")]
    release: String,
    /// The first machine, by ID or exact name, in place of the one that the hub chooses (ROL-025).
    #[arg(long)]
    first: Option<String>,
}

impl PlanArgs {
    /// Prints the planned steps, the machines left out, and why a start would be refused.
    ///
    /// # Errors
    /// [`Failure::NotFound`] for an unknown first machine; the hub's refusal of the version.
    pub async fn run(self, invocation: &Invocation) -> Result<(), Failure> {
        let hub = invocation.hub()?;
        let first_device_id = match &self.first {
            Some(first) => Some(resolve(&hub, first).await?),
            None => None,
        };
        let variables = update_plan::Variables {
            version: self.release,
            first_device_id,
        };
        let plan = hub.run::<UpdatePlan>(variables).await?.rollout_plan;
        invocation.output.data(&plan, table)
    }
}

/// Why a start would be refused, in words (K1 `RolloutPlanRefusal`).
fn refusal_words(name: &str) -> &'static str {
    match name {
        "NO_RELEASE" => "the hub holds no checked release of this version",
        "NO_MACHINE" => "no machine can take this release now",
        "FIRST_MACHINE" => "this machine cannot be first: leave out --first, or choose another",
        "IN_PROGRESS" => "a rollout is in progress",
        _ => "a reason that this version does not know",
    }
}

/// Why a machine is left out, in the words of its update state (K1 `RolloutLeftOutReason`).
fn left_out_words(name: &str) -> &'static str {
    match name {
        "NO_RELEASE" => "the hub holds no release of this version for its target",
        other => state_words(other).0,
    }
}

fn machine_words(machine: &update_plan::UpdatePlanRolloutPlanStepsMachines) -> String {
    let mut words = machine.device_name.clone();
    if machine.hub_computer {
        words.push_str(" (the hub's computer)");
    }
    if !machine.connected {
        words.push_str(" (not connected: it updates when it connects)");
    }
    words
}

fn table(plan: &Plan) -> Table {
    let mut table = Table::record();
    table.pair("Version", plan.version.as_str());
    for (number, step) in plan.steps.iter().enumerate() {
        let machines: Vec<String> = step.machines.iter().map(machine_words).collect();
        table.pair(&format!("Step {}", number + 1), machines.join(", "));
    }
    for machine in &plan.left_out {
        let reason = left_out_words(&enum_name(&machine.reason));
        let text = format!("{}: {reason}", machine.device_name);
        table.pair("Left out", Cell::toned(&text, Tone::Muted));
    }
    if let Some(refusal) = &plan.refusal {
        let text = format!("refused: {}", refusal_words(&enum_name(refusal)));
        table.pair("Start", Cell::toned(&text, Tone::Bad));
    }
    table
}
