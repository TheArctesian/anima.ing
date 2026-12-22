//! The installs of one device that run, and the step lines of one apply (HSE-025, R-825).
use schemars::JsonSchema;
use serde::Deserialize;

use super::recovery::{self, Page, Source, State};
use crate::{
    devices::get::resolve, failure::Failure, hub::Hub, invocation::Invocation, output::Table,
};

use super::super::documents::{
    ApplicationApplies, ApplicationApplyLog, CancelApplicationApply, application_applies,
    application_apply_log, cancel_application_apply,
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

#[derive(Debug, clap::Args)]
pub struct Cancel {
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
    let mut table = Table::new(vec!["APPLY", "APPLICATION", "STATE", "STEP", "REASON"]);
    for apply in list {
        table.row(vec![
            apply.id.as_str().into(),
            apply.application_id.as_str().into(),
            apply.state.as_str().into(),
            apply.step.as_deref().unwrap_or("").into(),
            apply.reason.as_deref().unwrap_or("").into(),
        ]);
    }
    table
}

impl Cancel {
    /// Cancel an apply that waits or pulls: the machine changes nothing (K10 Section 6.4.6,
    /// HOST-070). A login only: the hub refuses an API key (D-23).
    ///
    /// # Errors
    /// Missing apply, a refused cancel, or a refusal from the hub.
    pub async fn run(self, invocation: &Invocation) -> Result<(), Failure> {
        let answer = invocation
            .hub()?
            .run::<CancelApplicationApply>(cancel_application_apply::Variables { id: self.id })
            .await?
            .cancel_application_apply
            .ok_or_else(|| Failure::NotFound {
                message: "No Compose apply has that ID.".to_owned(),
                hint: None,
            })?;
        if let Some(refusal) = &answer.refusal {
            return Err(Failure::Conflict {
                message: refused(refusal).to_owned(),
            });
        }
        invocation.output.data(&answer.apply, |apply| {
            let mut table = Table::record();
            table.pair("Apply ID", apply.id.as_str());
            table.pair("State", apply.state.as_str());
            table.pair("Cancel", cancel_word(apply.cancel.as_ref()));
            table
        })
    }
}

fn refused(refusal: &cancel_application_apply::ApplicationApplyCancelRefusal) -> &'static str {
    use cancel_application_apply::ApplicationApplyCancelRefusal as Refusal;
    match refusal {
        Refusal::PROJECT_STOPPED => "Not cancelled: the new version is already starting.",
        Refusal::NOT_CANCELLABLE => {
            "Not cancelled: the machine runs an Anima too old to cancel an apply it holds."
        }
        Refusal::ENDED | Refusal::Other(_) => "Not cancelled: the apply has ended or is stopping.",
    }
}

fn cancel_word(
    cancel: Option<&cancel_application_apply::ApplicationApplyCancelState>,
) -> &'static str {
    use cancel_application_apply::ApplicationApplyCancelState as State;
    match cancel {
        Some(State::CANCELLED) => "cancelled; nothing changed",
        Some(State::ASKED) => "asked; the machine stops it before the start",
        Some(State::REFUSED) => "too late; the new version is starting",
        Some(State::Other(_)) | None => "",
    }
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
