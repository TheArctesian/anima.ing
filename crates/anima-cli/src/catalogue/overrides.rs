//! H75, exact typed Catalogue proposal and requester-only handoff.

pub(crate) mod api;

use std::str::FromStr;

use uuid::Uuid;

use self::api::{Change, Effective, Plan, Request, Value, usage};
use crate::{failure::Failure, invocation::Invocation, output::Table};

#[derive(Debug, Default, clap::Args)]
pub(crate) struct SettingsArgs {
    /// Set a reviewed loopback host port as SLOT=NUMBER.
    #[arg(long, value_parser = port)]
    port: Vec<Change>,
    /// Set a reviewed Boolean environment slot as SLOT=true or SLOT=false.
    #[arg(long, value_parser = boolean)]
    boolean: Vec<Change>,
    /// Set a reviewed integer environment slot as SLOT=NUMBER.
    #[arg(long, value_parser = integer)]
    integer: Vec<Change>,
    /// Set a reviewed environment choice as `SLOT=CHOICE_ID`.
    #[arg(long, value_parser = choice)]
    choice: Vec<Change>,
    /// Exact reviewed recipe revision. A preview can read the current revision.
    #[arg(long)]
    recipe_revision: Option<String>,
}

impl SettingsArgs {
    pub(super) fn requested(&self) -> bool {
        self.recipe_revision.is_some()
            || !(self.port.is_empty()
                && self.boolean.is_empty()
                && self.integer.is_empty()
                && self.choice.is_empty())
    }

    pub(super) fn settings(self) -> (Option<String>, Vec<Change>) {
        let changes = self
            .port
            .into_iter()
            .chain(self.boolean)
            .chain(self.integer)
            .chain(self.choice)
            .collect();
        (self.recipe_revision, changes)
    }
}

#[derive(Debug, clap::Args)]
pub struct ApplyArgs {
    /// Exact Catalogue entry ID.
    entry: String,
    /// Exact target device ID or name from the plan.
    device: String,
    /// Prepare the reviewed plan for a separate browser session.
    #[arg(long)]
    request: bool,
    /// Exact plan digest printed by the override preview.
    #[arg(long)]
    plan_digest: String,
    /// Reuse this generated UUID to recover an unconfirmed preparation.
    #[arg(long)]
    idempotency_key: Option<Uuid>,
    #[command(flatten)]
    settings: SettingsArgs,
}

impl ApplyArgs {
    pub(super) async fn run(self, invocation: &Invocation) -> Result<(), Failure> {
        if !self.request || !api::digest(&self.plan_digest) {
            return Err(usage(
                "Pass --request and the exact digest returned by catalogue plan.",
            ));
        }
        let (revision, changes) = self.settings.settings();
        if revision.is_none() {
            return Err(usage(
                "Pass the exact --recipe-revision returned by catalogue plan.",
            ));
        }
        let hub = invocation.hub()?;
        let proposal = api::proposal(&hub, (&self.entry, revision), &self.device, changes).await?;
        let key = self.idempotency_key.unwrap_or_else(Uuid::new_v4);
        invocation
            .output
            .note(&format!("Catalogue request idempotency key {key}."));
        let receipt = api::prepare(&hub, &proposal, &self.plan_digest, key).await?;
        invocation.output.data(&receipt, request_table)
    }
}

#[derive(Debug, clap::Args)]
pub struct StatusArgs {
    /// Exact override request ID returned by the preparation.
    id: Uuid,
}

impl StatusArgs {
    pub(super) async fn run(self, invocation: &Invocation) -> Result<(), Failure> {
        let request = api::status(&invocation.hub()?, self.id).await?;
        invocation.output.data(&request, request_table)
    }
}

pub(super) async fn preview(
    invocation: &Invocation,
    entry: &str,
    device: &str,
    settings: SettingsArgs,
) -> Result<(), Failure> {
    let (revision, changes) = settings.settings();
    let hub = invocation.hub()?;
    let proposal = api::proposal(&hub, (entry, revision), device, changes).await?;
    let planned = api::preview(&hub, &proposal).await?;
    invocation.output.data(&planned, plan_table)
}

fn setting<T: FromStr>(text: &str, typed: impl FnOnce(T) -> Value) -> Result<Change, String> {
    let (slot, value) = text.split_once('=').ok_or("Expected SLOT=VALUE.")?;
    if slot.is_empty() || value.is_empty() {
        return Err("A slot and its typed value are required.".to_owned());
    }
    let value = value
        .parse()
        .map_err(|_| "The override value has the wrong type.")?;
    Ok(Change {
        slot: slot.to_owned(),
        value: typed(value),
    })
}

fn port(value: &str) -> Result<Change, String> {
    setting(value, Value::PublishedPort)
}
fn boolean(value: &str) -> Result<Change, String> {
    setting(value, Value::EnvironmentBoolean)
}
fn integer(value: &str) -> Result<Change, String> {
    setting(value, Value::EnvironmentInteger)
}
fn choice(value: &str) -> Result<Change, String> {
    setting(value, Value::EnvironmentChoice)
}

fn display(value: &Effective) -> String {
    match value {
        Effective::Port {
            service,
            published_port,
            container_port,
            protocol,
            bind_scope,
        } => {
            format!("{published_port} → {service}:{container_port} ({protocol}, {bind_scope})")
        }
        Effective::Boolean { enabled } => enabled.to_string(),
        Effective::Integer { number } => number.to_string(),
        Effective::Choice { choice } => choice.clone(),
    }
}

fn plan_table(plan: &Plan) -> Table {
    let mut table = Table::record();
    table.pair("Recipe", format!("{} ({})", plan.entry_name, plan.entry_id));
    table.pair("Recipe revision", plan.recipe_revision.as_str());
    table.pair(
        "Machine",
        format!("{} ({})", plan.device_name, plan.device_id),
    );
    table.pair("Plan digest", plan.digest.as_str());
    for setting in &plan.effective {
        table.pair(
            &setting.label,
            format!(
                "{} → {}",
                display(&setting.default),
                display(&setting.effective)
            ),
        );
    }
    table
}

fn request_table(request: &Request) -> Table {
    let mut table = plan_table(&request.plan);
    table.pair("Request", request.id.to_string());
    table.pair("Application", request.application_id.to_string());
    table.pair("Review", request.review_path.as_str());
    table.pair("Request state", request.state.as_str());
    table.pair("Admission", request.admission.state.as_str());
    if let Some(job) = request.job_id {
        table.pair("Job", job.to_string());
        if let Some(state) = &request.job_state {
            table.pair("Job state", state.as_str());
        }
        if let Some(outcome) = &request.outcome {
            table.pair("Outcome", outcome.as_str());
        }
        if let Some(health) = &request.health {
            table.pair("Health", health.as_str());
        }
    }
    table
}
