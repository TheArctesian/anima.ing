//! Record-only settings of an exact installation (H89).

pub(crate) mod diff;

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
        configuration,
    })
}

fn detail(value: &RecordedObservation) -> Table {
    let mut table = Table::record();
    table.pair("Application", value.application_id.to_string());
    table.pair("Machine", value.device_id.to_string());
    let Some(config) = &value.configuration else {
        table.pair("Configuration", "Unavailable for this installation.");
        return table;
    };
    table.pair("Configuration", enum_name(&config.state));
    if let Some(recorded) = &config.recorded {
        table.pair("Version", recorded.version.as_str());
        table.pair("Recorded", recorded.recorded_at.as_str());
        for service in &recorded.services {
            let policy = service.restart_policy.as_ref().map_or_else(
                || "No declaration".to_owned(),
                |restart| {
                    let mode = enum_name(&restart.mode);
                    match (mode.as_str(), restart.failure_limit.as_deref()) {
                        ("ON_FAILURE", Some("0")) => "On failure (no retry limit)".to_owned(),
                        (_, Some(limit)) => format!("{mode} ({limit} retries)"),
                        (_, None) => mode,
                    }
                },
            );
            table.pair(&service.service, policy);
        }
    }
    table
}
