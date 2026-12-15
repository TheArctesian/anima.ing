//! Record-only settings of an exact installation (H89).

pub(crate) mod diff;

use anima_applications_wire::{
    configuration::Mode,
    reliability::{self, RestartLadder},
};
use serde::Serialize;
use uuid::Uuid;

use crate::{
    failure::Failure,
    hub::Hub,
    output::{Output, Table, text::enum_name},
};

use super::documents::{ApplicationConfiguration, application_configuration as k1};

#[derive(Debug, clap::Args)]
pub struct Args {
    /// The exact managed application UUID.
    application: Uuid,
    /// The exact enrolled machine UUID of this installation.
    #[arg(long)]
    device: Uuid,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct RecordedObservation {
    application_id: Uuid,
    device_id: Uuid,
    configuration: Option<k1::ApplicationConfigurationManagedApplicationConfig>,
    reliability: RestartLadder,
}

impl Args {
    pub(super) async fn run(self, hub: &Hub, output: Output) -> Result<(), Failure> {
        let observation = read(hub, (self.application, self.device)).await?;
        output.data(&observation, detail)
    }
}

pub(crate) async fn read(
    hub: &Hub,
    (application_id, device_id): (Uuid, Uuid),
) -> Result<RecordedObservation, Failure> {
    if application_id.is_nil() || device_id.is_nil() {
        return Err(Failure::Usage {
            message: "Choose an exact application and machine UUID.".to_owned(),
            hint: None,
        });
    }
    let application = application_id.to_string();
    let device = device_id.to_string();
    let mut configuration = hub
        .run::<ApplicationConfiguration>(k1::Variables {
            application_id: application.clone(),
            device_id: device.clone(),
        })
        .await?
        .managed_application_config;
    if configuration
        .as_ref()
        .is_some_and(|row| row.application_id != application || row.device_id != device)
    {
        return Err(Failure::NotDelivered {
            message:
                "The recorded configuration did not match the selected application and machine."
                    .to_owned(),
        });
    }
    // Only a settled record may supply declarations to the table, JSON or MCP.
    if let Some(row) = &mut configuration
        && enum_name(&row.state) != "RECORDED"
    {
        row.recorded = None;
    }
    Ok(RecordedObservation {
        application_id,
        device_id,
        reliability: reliability::ladder(None, supervisor_restarts(configuration.as_ref())),
        configuration,
    })
}

fn supervisor_restarts(
    configuration: Option<&k1::ApplicationConfigurationManagedApplicationConfig>,
) -> bool {
    let Some(recorded) = configuration.and_then(|row| row.recorded.as_ref()) else {
        return false;
    };
    recorded
        .services
        .iter()
        .filter_map(recorded_mode)
        .any(reliability::restarts_exit)
}

fn recorded_mode(
    service: &k1::ApplicationConfigurationManagedApplicationConfigRecordedServices,
) -> Option<Mode> {
    let policy = service.restart_policy.as_ref()?;
    match enum_name(&policy.mode).as_str() {
        "NO" => Some(Mode::No),
        "ALWAYS" => Some(Mode::Always),
        "UNLESS_STOPPED" => Some(Mode::UnlessStopped),
        "ON_FAILURE" => Some(Mode::OnFailure),
        _ => None,
    }
}

fn detail(value: &RecordedObservation) -> Table {
    let mut table = Table::record();
    table.pair("Application", value.application_id.to_string());
    table.pair("Machine", value.device_id.to_string());
    let Some(config) = &value.configuration else {
        table.pair("Configuration", "Unavailable for this installation.");
        ladder_rows(&mut table, value);
        return table;
    };
    table.pair("Configuration", enum_name(&config.state));
    if let Some(recorded) = &config.recorded {
        table.pair("Version", recorded.version.as_str());
        table.pair("Recorded", recorded.recorded_at.as_str());
        for service in &recorded.services {
            table.pair(&service.service, policy_text(service));
        }
    }
    ladder_rows(&mut table, value);
    table
}

fn policy_text(
    service: &k1::ApplicationConfigurationManagedApplicationConfigRecordedServices,
) -> String {
    service.restart_policy.as_ref().map_or_else(
        || "No declaration".to_owned(),
        |restart| {
            let mode = enum_name(&restart.mode);
            match (mode.as_str(), restart.failure_limit.as_deref()) {
                ("NO", _) => "No restart on exit".to_owned(),
                ("ALWAYS", _) => "Always restart on exit".to_owned(),
                ("UNLESS_STOPPED", _) => "Restart unless stopped".to_owned(),
                ("ON_FAILURE", Some("0")) => "On failure (no retry limit)".to_owned(),
                ("ON_FAILURE", Some("1")) => "On failure (up to 1 retry)".to_owned(),
                ("ON_FAILURE", Some(limit)) => format!("On failure (up to {limit} retries)"),
                ("ON_FAILURE", None) => "On failure (no limit declared)".to_owned(),
                _ => mode,
            }
        },
    )
}

fn exit_summary(value: &RecordedObservation) -> &'static str {
    if value.reliability.action.supervisor_restarts_exit {
        return "At least one service may restart on exit under its recorded policy.";
    }
    let recorded = value
        .configuration
        .as_ref()
        .and_then(|row| row.recorded.as_ref());
    let disabled = recorded.is_some_and(|record| {
        !record.services.is_empty()
            && record
                .services
                .iter()
                .all(|service| recorded_mode(service) == Some(Mode::No))
    });
    if disabled {
        "All recorded service policies disable restart on exit."
    } else {
        "Unknown. No recorded policy confirms a restart on exit."
    }
}

fn ladder_rows(table: &mut Table, value: &RecordedObservation) {
    let ladder = &value.reliability;
    let seconds = ladder.downtime_threshold_seconds;
    let downtime = if ladder.downtime_threshold_is_default {
        format!(
            "{} minutes ({seconds} seconds, platform default, informational only)",
            seconds / 60
        )
    } else {
        format!("{seconds} seconds (this application, informational only)")
    };
    table.pair("Downtime threshold", downtime);
    table.pair("Same-machine restart", exit_summary(value));
    table.pair(
        "Health checks",
        "Health status alone does not trigger a restart.",
    );
    table.pair("Failover", "No automatic rollback.");
    table.pair("Another machine", "Not moved");
}
