//! Bring a managed application back to the images of its kept version, and read the result with
//! its health (task H19; HOST-032, HOST-033; K10 Section 6.4.9). It does not bring back data.
use crate::{failure::Failure, hub::Hub, invocation::Invocation, output::Table};

use super::super::documents::{
    ApplicationBackStatus, QueueApplicationBack, application_back_status, queue_application_back,
};

#[derive(Debug, clap::Args)]
pub struct Back {
    /// The managed application ID printed by apply or application inventory.
    application: String,
}

#[derive(Debug, clap::Args)]
pub struct Status {
    /// The ID printed when the way back was queued.
    id: String,
}

impl Back {
    /// Queue the way back.
    ///
    /// # Errors
    /// An application that Anima did not install, or a refusal from the hub.
    pub async fn run(self, invocation: &Invocation) -> Result<(), Failure> {
        let answer = queue(&invocation.hub()?, self.application).await?;
        let value = serde_json::to_value(&answer).unwrap_or_default();
        invocation.output.data(&answer, |_| record(&value))
    }
}

impl Status {
    /// Read the latest state of this way back.
    ///
    /// # Errors
    /// An unknown ID or a refusal from the hub.
    pub async fn run(self, invocation: &Invocation) -> Result<(), Failure> {
        let answer = status(&invocation.hub()?, self.id).await?;
        let value = serde_json::to_value(&answer).unwrap_or_default();
        invocation.output.data(&answer, |_| record(&value))
    }
}

/// Queue the way back of one application.
///
/// # Errors
/// An application that Anima did not install, or a refusal from the hub.
pub async fn queue(
    hub: &Hub,
    application_id: String,
) -> Result<queue_application_back::QueueApplicationBackQueueApplicationBack, Failure> {
    let application_id =
        uuid::Uuid::parse_str(&application_id).map_or(application_id, |uuid| uuid.to_string());
    let response = hub
        .run::<QueueApplicationBack>(queue_application_back::Variables {
            application_id: application_id.clone(),
        })
        .await?
        .queue_application_back;
    if response.id.is_empty() || response.application_id != application_id {
        return Err(Failure::Conflict {
            message: "The Hub returned a receipt for a different managed application.".to_owned(),
        });
    }
    Ok(response)
}

/// Read the state of a way back, its health and whether data was not brought back.
///
/// # Errors
/// An unknown ID or a refusal from the hub.
pub async fn status(
    hub: &Hub,
    id: String,
) -> Result<application_back_status::ApplicationBackStatusApplicationBack, Failure> {
    let id = uuid::Uuid::parse_str(&id).map_or(id, |uuid| uuid.to_string());
    hub.run::<ApplicationBackStatus>(application_back_status::Variables { id: id.clone() })
        .await?
        .application_back
        .filter(|response| response.id == id)
        .ok_or_else(|| Failure::NotFound {
            message: "No way back of an application has that ID.".to_owned(),
            hint: None,
        })
}

/// One table for the queue answer and the status answer, which have the same fields.
fn record(value: &serde_json::Value) -> Table {
    let text = |key: &str| value[key].as_str().unwrap_or_default().to_owned();
    let mut table = Table::record();
    table.pair("Way back ID", text("id"));
    table.pair("Application ID", text("applicationId"));
    table.pair("Device ID", text("deviceId"));
    table.pair("State", text("state"));
    if let Some(reason) = value["reason"].as_str() {
        table.pair("Reason", reason);
    }
    if let Some(health) = value["health"].as_str() {
        table.pair("Health", health);
    }
    table.pair(
        "Data",
        if value["dataNotRestored"] == true {
            "Not brought back: the volumes keep the data of the newer version."
        } else {
            "The way back changes images only; it does not bring back data."
        },
    );
    if value["reason"] == "nothing_kept" {
        table.pair(
            "Next step",
            "No earlier version is kept. An update keeps one unless --discard-previous is given.",
        );
    }
    table
}
