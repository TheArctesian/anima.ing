//! `anima daemon key`: the device key with which a device's daemon signs its requests (K10
//! Section 15.7). Only a login or browser token changes a key; the hub refuses an API key.

use serde_json::Value;

use super::documents::{
    DaemonKeyConfirm, DaemonKeyRemove, DaemonKeyRotate, DaemonKeyShow, daemon_key_confirm,
    daemon_key_remove, daemon_key_rotate, daemon_key_show,
};
use crate::devices::get::resolve;
use crate::failure::{Failure, Hint};
use crate::invocation::Invocation;
use crate::output::Table;

#[derive(Debug, clap::Subcommand)]
pub enum KeyCommand {
    /// Show the confirmed key and the key that waits for the operator.
    Show(DeviceArg),
    /// Confirm the waiting key; first compare its ID with the one in the daemon's log on the device.
    Confirm(ConfirmArgs),
    /// Make the daemon renew its token with a new key at once.
    Rotate(DeviceArg),
    /// Remove each key: the device gets nothing that needs one until a new key is confirmed.
    Remove(DeviceArg),
}

#[derive(Debug, clap::Args)]
pub struct DeviceArg {
    /// The device's ID or its exact name.
    device: String,
}

#[derive(Debug, clap::Args)]
pub struct ConfirmArgs {
    /// The device's ID or its exact name.
    device: String,
    /// The ID of the waiting key, as the device shows it.
    key_id: String,
}

impl KeyCommand {
    /// Runs the command and prints the device's keys.
    ///
    /// # Errors
    /// [`Failure::NotFound`] for an unknown device; [`Failure::Usage`] when it cannot ask; the
    /// hub's refusal.
    pub async fn run(self, invocation: &Invocation) -> Result<(), Failure> {
        let hub = invocation.hub()?;
        let device = match self {
            Self::Show(args) => {
                let device_id = resolve(&hub, &args.device).await?;
                let answer = hub
                    .run::<DaemonKeyShow>(daemon_key_show::Variables {
                        device_id: device_id.clone(),
                    })
                    .await?;
                let device = answer.device.ok_or_else(|| Failure::NotFound {
                    message: format!("No device has the ID {device_id}."),
                    hint: Some(Hint::run("anima device list")),
                })?;
                as_json(&device)
            }
            Self::Confirm(args) => {
                let device_id = resolve(&hub, &args.device).await?;
                let question = format!("Confirm the key {} of {}?", args.key_id, args.device);
                invocation.prompter.confirm(&question)?;
                let variables = daemon_key_confirm::Variables {
                    device_id,
                    key_id: args.key_id,
                };
                as_json(
                    &hub.run::<DaemonKeyConfirm>(variables)
                        .await?
                        .confirm_device_key,
                )
            }
            Self::Rotate(args) => {
                let device_id = resolve(&hub, &args.device).await?;
                let variables = daemon_key_rotate::Variables { device_id };
                as_json(
                    &hub.run::<DaemonKeyRotate>(variables)
                        .await?
                        .rotate_device_key,
                )
            }
            Self::Remove(args) => {
                let device_id = resolve(&hub, &args.device).await?;
                let question = format!(
                    "Remove the keys of {}? It gets no work and no secret until a new key is confirmed.",
                    args.device
                );
                invocation.prompter.confirm(&question)?;
                let variables = daemon_key_remove::Variables { device_id };
                as_json(
                    &hub.run::<DaemonKeyRemove>(variables)
                        .await?
                        .remove_device_key,
                )
            }
        };
        invocation.output.data(&device, keys)
    }
}

fn as_json<T: serde::Serialize>(value: &T) -> Value {
    serde_json::to_value(value).unwrap_or(Value::Null)
}

/// One row for each key of the device.
fn keys(device: &Value) -> Table {
    let mut table = Table::new(vec!["KEY", "KIND", "STATE", "ADDED", "FROM", "LAST SIGNED"]);
    let empty = Vec::new();
    let keys = device["deviceKeys"].as_array().unwrap_or(&empty);
    for key in keys {
        let mut state = text(key, "state").to_lowercase();
        if key["acceptedOnFirstUse"].as_bool() == Some(true) {
            state.push_str(" (first use)");
        }
        table.row(vec![
            text(key, "keyId").into(),
            text(key, "kind").to_lowercase().into(),
            state.into(),
            text(key, "addedAt").into(),
            text(key, "address").into(),
            text(key, "lastSignedAt").into(),
        ]);
    }
    table
}

fn text(value: &Value, field: &str) -> String {
    match &value[field] {
        Value::String(text) => text.clone(),
        Value::Null => "-".to_owned(),
        other => other.to_string(),
    }
}
