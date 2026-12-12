//! Remove a managed application that Anima installed, and read what the removal took away
//! (task H6; K10 Section 6.4.8). Only a login queues it: with `--volumes` it deletes data.
use crate::{failure::Failure, hub::Hub, invocation::Invocation, output::Table};

use super::super::documents::{
    ApplicationRemoveStatus, QueueApplicationRemove, application_remove_status,
    queue_application_remove,
};

#[derive(Debug, clap::Args)]
pub struct Remove {
    /// The application ID that the apply printed.
    application: String,
    /// Also delete the named volumes and bind folders of the application. The device refuses it
    /// unless its setting "The hub may delete volumes" is on.
    #[arg(long)]
    volumes: bool,
    /// Also remove the images pulled for the application that no container uses.
    #[arg(long)]
    images: bool,
}

#[derive(Debug, clap::Args)]
pub struct Status {
    /// Removal ID printed when the removal was queued.
    id: String,
}

impl Remove {
    /// Queue the removal as the signed-in operator.
    ///
    /// # Errors
    /// An application that Anima did not install, or a refusal from the hub.
    pub async fn run(self, invocation: &Invocation) -> Result<(), Failure> {
        let input = queue_application_remove::ApplicationRemoveInput {
            application_id: self.application,
            volumes: self.volumes,
            images: self.images,
        };
        let answer = invocation
            .hub()?
            .run::<QueueApplicationRemove>(queue_application_remove::Variables { input })
            .await?
            .queue_application_remove;
        let value = serde_json::to_value(&answer).unwrap_or_default();
        invocation.output.data(&answer, |_| record(&value))
    }
}

impl Status {
    /// Read the latest state of this removal.
    ///
    /// # Errors
    /// Missing removal or a refusal from the hub.
    pub async fn run(self, invocation: &Invocation) -> Result<(), Failure> {
        let answer = status(&invocation.hub()?, self.id).await?;
        let value = serde_json::to_value(&answer).unwrap_or_default();
        invocation.output.data(&answer, |_| record(&value))
    }
}

/// Read the removal's state and what it took away.
///
/// # Errors
/// Missing removal or a refusal from the hub.
pub async fn status(
    hub: &Hub,
    id: String,
) -> Result<application_remove_status::ApplicationRemoveStatusApplicationRemove, Failure> {
    hub.run::<ApplicationRemoveStatus>(application_remove_status::Variables { id })
        .await?
        .application_remove
        .ok_or_else(|| Failure::NotFound {
            message: "No application removal has that ID.".to_owned(),
            hint: None,
        })
}

/// One table for the queue answer and the status answer, which have the same fields.
fn record(value: &serde_json::Value) -> Table {
    let text = |key: &str| value[key].as_str().unwrap_or_default().to_owned();
    let mut table = Table::record();
    table.pair("Removal ID", text("id"));
    table.pair("Application ID", text("applicationId"));
    table.pair("Device ID", text("deviceId"));
    table.pair("State", text("state"));
    if let Some(reason) = value["reason"].as_str() {
        table.pair("Reason", reason);
    }
    let asked = |key: &str| if value[key] == true { "yes" } else { "no" };
    table.pair("Delete volumes", asked("volumes"));
    table.pair("Remove images", asked("images"));
    for (key, label) in [
        ("containers", "Containers removed"),
        ("networks", "Networks removed"),
        ("volumes", "Reported volume count"),
        ("images", "Images removed"),
    ] {
        if let Some(count) = value["removed"][key]["count"].as_u64() {
            table.pair(label, count.to_string());
        }
    }
    if value["state"] == "done" && value["volumes"] == true {
        if value["removed"]["volumes"]["count"].is_null() {
            table.pair("Reported volume count", "Unavailable".to_owned());
        }
        table.pair(
            "Storage evidence",
            "Check the machine to confirm which named volumes and bind data remain.".to_owned(),
        );
    }
    if value["reason"] == "not_at_machine" {
        table.pair(
            "Next step",
            "Turn on \"The hub may delete volumes\" on the device, or remove without --volumes.",
        );
    }
    table
}
