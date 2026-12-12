//! The installs of one device that run, and the step lines of one apply (HSE-025, R-825).
use schemars::JsonSchema;
use serde::Deserialize;

use super::recovery::{self, Page, Source, State};
use crate::{
    devices::get::resolve, failure::Failure, hub::Hub, invocation::Invocation, output::Table,
};

use super::super::documents::{
    ApplicationApplies, ApplicationApplyLog, application_applies, application_apply_log,
};

#[derive(Debug, clap::Args, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Applies {
    /// An enrolled device's ID or exact name. Required outside recovery mode.
    #[arg(required_unless_present = "recover")]
    pub(super) device: Option<String>,
    /// Recover previously submitted operations under the current credential.
    #[arg(long)]
    #[serde(default)]
    recover: bool,
    /// Filter recovery results by application ID.
    #[arg(long, requires = "recover")]
    pub(super) application: Option<String>,
    /// Filter recovery results by their current work state.
    #[arg(long, requires = "recover", value_enum)]
    pub(super) state: Option<State>,
    /// Filter recovery results by authorized source.
    #[arg(long, requires = "recover", value_enum)]
    pub(super) source: Option<Source>,
    /// Recovery page size, from 1 to 50.
    #[arg(long, requires = "recover", value_parser = clap::value_parser!(i32).range(1..=50))]
    pub(super) first: Option<i32>,
    /// Read the next recovery page with the same filters.
    #[arg(long, requires = "recover")]
    pub(super) after: Option<String>,
}

pub enum ApplyRead {
    Device(Vec<application_applies::ApplicationAppliesApplicationApplies>),
    Recovery(Page),
}

#[derive(Debug, clap::Args)]
pub struct Log {
    /// Apply ID printed when the apply was queued.
    id: String,
}

impl Applies {
    /// Print the recent device applies or recover operations in this credential's scope.
    ///
    /// # Errors
    /// An unknown device or a refusal from the hub.
    pub async fn run(self, invocation: &Invocation) -> Result<(), Failure> {
        match self.read(&invocation.hub()?).await? {
            ApplyRead::Device(applies) => invocation.output.data(&applies, device_table),
            ApplyRead::Recovery(page) => {
                invocation.output.data(&page, recovery::table)?;
                recovery::note_next(&page, invocation);
                Ok(())
            }
        }
    }

    /// # Errors
    /// A recovery option needs recovery mode, the device is unknown, or the Hub refuses.
    pub async fn read(self, hub: &Hub) -> Result<ApplyRead, Failure> {
        if self.recover {
            return recovery::read(hub, self).await.map(ApplyRead::Recovery);
        }
        if self.application.is_some()
            || self.state.is_some()
            || self.source.is_some()
            || self.first.is_some()
            || self.after.is_some()
        {
            return Err(Failure::Usage {
                message: "These filters require recovery mode.".to_owned(),
                hint: None,
            });
        }
        let device = self
            .device
            .as_deref()
            .ok_or_else(|| Failure::missing("A machine", "device"))?;
        list(hub, device).await.map(ApplyRead::Device)
    }
}

fn device_table(list: &Vec<application_applies::ApplicationAppliesApplicationApplies>) -> Table {
    let mut table = Table::new(vec!["APPLY", "APPLICATION", "STATE", "REASON"]);
    for apply in list {
        table.row(vec![
            apply.id.as_str().into(),
            apply.application_id.as_str().into(),
            apply.state.as_str().into(),
            apply.reason.as_deref().unwrap_or("").into(),
        ]);
    }
    table
}

impl Log {
    /// Print the step lines of the apply. A login only: the hub refuses an API key (D-23).
    ///
    /// # Errors
    /// Missing apply or a refusal from the hub.
    pub async fn run(self, invocation: &Invocation) -> Result<(), Failure> {
        let answer = invocation
            .hub()?
            .run::<ApplicationApplyLog>(application_apply_log::Variables { id: self.id })
            .await?
            .application_apply
            .ok_or_else(|| Failure::NotFound {
                message: "No Compose apply has that ID.".to_owned(),
                hint: None,
            })?;
        invocation.output.data(&answer, |value| {
            let mut table = Table::record();
            table.pair("Apply ID", value.id.as_str());
            table.pair("Log", value.log.as_str());
            table
        })
    }
}

/// The applies of one device that run, or that ended in the last 15 minutes.
///
/// # Errors
/// An unknown device or a refusal from the hub.
pub async fn list(
    hub: &Hub,
    device: &str,
) -> Result<Vec<application_applies::ApplicationAppliesApplicationApplies>, Failure> {
    let device_id = resolve(hub, device).await?;
    Ok(hub
        .run::<ApplicationApplies>(application_applies::Variables { device_id })
        .await?
        .application_applies)
}
