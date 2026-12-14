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
    let configuration = hub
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
    recorded.services.iter().any(|service| {
        service.restart_policy.as_ref().is_some_and(|policy| {
            recorded_mode(&enum_name(&policy.mode)).is_some_and(reliability::restarts_exit)
        })
    })
}

fn recorded_mode(name: &str) -> Option<Mode> {
    match name {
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
        ladder_rows(&mut table, &value.reliability);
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
    ladder_rows(&mut table, &value.reliability);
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
                ("ON_FAILURE", Some("0")) => "On failure (no retry limit)".to_owned(),
                (_, Some(limit)) => format!("{mode} ({limit} retries)"),
                (_, None) => mode,
            }
        },
    )
}

fn ladder_rows(table: &mut Table, ladder: &RestartLadder) {
    let downtime = if ladder.downtime_threshold_is_default {
        format!(
            "{} seconds (platform default)",
            ladder.downtime_threshold_seconds
        )
    } else {
        format!(
            "{} seconds (this application)",
            ladder.downtime_threshold_seconds
        )
    };
    table.pair("Downtime threshold", downtime);
    table.pair(
        "Same-machine restart",
        if ladder.action.supervisor_restarts_exit {
            "Docker restarts the container after it exits."
        } else {
            "Docker does not restart the container after it exits."
        },
    );
    table.pair("Failover", "Health-check restart");
    table.pair("Another machine", "Not moved");
}
