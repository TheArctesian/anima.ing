//! `anima device keep-awake`: the daemon of a device keeps its computer awake (K8 Section 15), so
//! nobody runs a command on that computer for it.

use graphql_client::GraphQLQuery;
use serde::Serialize;

use self::keep_awake_set::{KeepAwakeMode, KeepAwakeSetSetDeviceKeepAwake};
use super::documents::device_get::DeviceGetDeviceKeepAwake;
use super::get::resolve;
use crate::failure::Failure;
use crate::hub::{Hub, HubError};
use crate::invocation::Invocation;
use crate::output::Table;
use crate::output::text::enum_name;

#[derive(GraphQLQuery)]
#[graphql(
    schema_path = "schema.graphql",
    query_path = "src/devices/keep_awake/set.graphql",
    response_derives = "Debug, Serialize",
    variables_derives = "Debug"
)]
struct KeepAwakeSet;

#[derive(Debug, clap::Args)]
pub struct KeepAwakeArgs {
    /// The device's ID or its exact name.
    device: String,
    /// When the computer stays awake.
    #[arg(value_enum)]
    mode: Mode,
}

/// K1 `KeepAwakeMode`, and the default of the hub.
#[derive(Clone, Copy, Debug, clap::ValueEnum)]
pub enum Mode {
    /// The daemon never keeps the computer awake.
    Never,
    /// While the computer has mains power.
    OnMains,
    /// Also on its battery.
    Always,
    /// On mains for a device that hosts applications, else never.
    Default,
}

impl KeepAwakeArgs {
    /// Sets the mode and prints the setting.
    ///
    /// # Errors
    /// [`Failure`] for an unknown device or the hub's refusal.
    pub async fn run(self, invocation: &Invocation) -> Result<(), Failure> {
        let hub = invocation.hub()?;
        let device_id = resolve(&hub, &self.device).await?;
        let setting = set(&hub, device_id, self.mode).await?;
        invocation.output.data(&setting, |setting| {
            let mut table = Table::record();
            table.pair("Keep awake", setting.words());
            table
        })?;
        if setting.state.is_none() {
            invocation.output.note(
                "The daemon of this device does not report that it follows this setting. \
                 Install or update its Anima daemon.",
            );
        } else {
            invocation
                .output
                .note("The daemon follows the setting after its next connection to the hub.");
        }
        Ok(())
    }
}

/// Asks the hub for `mode`; the tool and the command share it.
///
/// # Errors
/// [`HubError`] for the hub's refusal.
pub(crate) async fn set(hub: &Hub, device_id: String, mode: Mode) -> Result<Setting, HubError> {
    let mode = match mode {
        Mode::Never => Some(KeepAwakeMode::NEVER),
        Mode::OnMains => Some(KeepAwakeMode::ON_MAINS),
        Mode::Always => Some(KeepAwakeMode::ALWAYS),
        Mode::Default => None,
    };
    let variables = keep_awake_set::Variables { device_id, mode };
    Ok(hub
        .run::<KeepAwakeSet>(variables)
        .await?
        .set_device_keep_awake
        .into())
}

/// K1 `DeviceKeepAwake`, from either document.
#[derive(Debug, Serialize)]
pub struct Setting {
    chosen: Option<String>,
    effective: String,
    state: Option<String>,
}

impl Setting {
    /// The mode with what the daemon does now.
    #[must_use]
    pub fn words(&self) -> String {
        let mode = match self.effective.as_str() {
            "NEVER" => "never",
            "ON_MAINS" => "on mains power",
            "ALWAYS" => "always",
            other => other,
        };
        let default = if self.chosen.is_none() {
            " (default)"
        } else {
            ""
        };
        let state = match self.state.as_deref() {
            None => "the daemon does not report it",
            Some("HELD") => "awake now",
            Some("HELD_IDLE") => "awake now, but its desktop can still make it sleep",
            Some("OFF") => "can sleep",
            Some("ON_BATTERY") => "can sleep, it runs on its battery",
            Some("POWER_UNKNOWN") => "can sleep, its power source cannot be read",
            Some("UNAVAILABLE") => "can sleep, the system refused the hold",
            Some("UNSUPPORTED") => "not supported on this system",
            Some(other) => other,
        };
        format!("{mode}{default}; {state}")
    }
}

impl From<KeepAwakeSetSetDeviceKeepAwake> for Setting {
    fn from(setting: KeepAwakeSetSetDeviceKeepAwake) -> Self {
        Self {
            chosen: setting.chosen.as_ref().map(enum_name),
            effective: enum_name(&setting.effective),
            state: setting.state.as_ref().map(enum_name),
        }
    }
}

impl From<&DeviceGetDeviceKeepAwake> for Setting {
    fn from(setting: &DeviceGetDeviceKeepAwake) -> Self {
        Self {
            chosen: setting.chosen.as_ref().map(enum_name),
            effective: enum_name(&setting.effective),
            state: setting.state.as_ref().map(enum_name),
        }
    }
}
