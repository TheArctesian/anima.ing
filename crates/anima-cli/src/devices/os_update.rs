//! `anima device os-update`: the signed updates of Anima OS on one device, its automatic switch
//! and its history, and the list of the OS devices of the fleet (OS5-R1, R-905, AOS-034).

pub mod reports;

use graphql_client::GraphQLQuery;

use crate::{failure::Failure, hub::scalars::JSON, invocation::Invocation, output::Table};

#[derive(GraphQLQuery)]
#[graphql(
    schema_path = "schema.graphql",
    query_path = "src/devices/os_update.graphql",
    response_derives = "Debug, Serialize"
)]
pub struct DeviceOsUpdate;

#[derive(GraphQLQuery)]
#[graphql(
    schema_path = "schema.graphql",
    query_path = "src/devices/os_update.graphql",
    response_derives = "Debug, Serialize"
)]
pub struct RequestDeviceOsUpdate;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, clap::ValueEnum)]
pub enum Action {
    #[default]
    Status,
    Check,
    Download,
    Activate,
    Rollback,
    Schedule,
    CancelWindow,
    /// Turn unattended activation on or off: `automatic on` or `automatic off` (R-905).
    Automatic,
    /// The device's update history, newest first (AOS-034).
    History,
}

/// The owner's switch of unattended activation.
#[derive(Clone, Copy, Debug, PartialEq, Eq, clap::ValueEnum)]
pub enum Switch {
    On,
    Off,
}

#[derive(Debug, clap::Subcommand)]
pub enum OsUpdateCommand {
    /// List the Anima OS devices: release, waiting release, channel, boot state, automatic
    /// switch and last check, with the oldest release marked when the fleet runs more than one.
    /// A device named `list` is given by its ID.
    List,
}

#[derive(Debug, clap::Args)]
#[command(args_conflicts_with_subcommands = true, subcommand_negates_reqs = true)]
pub struct OsUpdateArgs {
    #[command(subcommand)]
    command: Option<OsUpdateCommand>,
    /// The device's ID or exact name.
    #[arg(required = true)]
    device: Option<String>,
    #[arg(value_enum, default_value = "status")]
    action: Action,
    /// With `automatic`: on or off.
    #[arg(value_enum)]
    switch: Option<Switch>,
    /// Confirm that activation or rollback restarts the device.
    #[arg(long)]
    confirm_restart: bool,
    /// The selected action's review revision from the device's update status.
    #[arg(long)]
    review_revision: Option<String>,
    /// Start of the scheduled restart window, in Unix seconds.
    #[arg(long)]
    starts_at: Option<u64>,
    /// End of the scheduled restart window, in Unix seconds.
    #[arg(long)]
    ends_at: Option<u64>,
    /// Activation window ID from status, for cancel-window.
    #[arg(long)]
    window_id: Option<String>,
}

#[derive(GraphQLQuery)]
#[graphql(
    schema_path = "schema.graphql",
    query_path = "src/devices/os_update.graphql",
    response_derives = "Debug, Serialize"
)]
struct WindowDeviceOsUpdate;

impl OsUpdateArgs {
    async fn window(self, hub: &crate::hub::Hub, device_id: String) -> Result<JSON, Failure> {
        use window_device_os_update::{OsUpdateAction, OsUpdateRequest, Variables};
        let action = match (
            self.action,
            self.starts_at,
            self.ends_at,
            self.window_id.as_ref(),
        ) {
            (Action::Schedule, Some(_), Some(_), None) => OsUpdateAction::SCHEDULE,
            (Action::CancelWindow, None, None, Some(_)) => OsUpdateAction::CANCEL_WINDOW,
            _ => return Err(Failure::Usage {
                message:
                    "Use --starts-at and --ends-at for schedule, or --window-id for cancel-window."
                        .into(),
                hint: None,
            }),
        };
        let input = OsUpdateRequest {
            action,
            confirmed: self.confirm_restart,
            review_revision: self.review_revision,
            starts_at: self.starts_at.map(|v| v.to_string()),
            ends_at: self.ends_at.map(|v| v.to_string()),
            window_id: self.window_id,
        };
        let result = hub
            .run::<WindowDeviceOsUpdate>(Variables { device_id, input })
            .await?;
        Ok(serde_json::json!({"requested": result.request_device_os_update}))
    }

    /// # Errors
    /// The hub refuses an unavailable update channel or an unconfirmed restart.
    pub async fn run(self, invocation: &Invocation) -> Result<(), Failure> {
        let device = match (&self.command, self.device.clone()) {
            (Some(OsUpdateCommand::List), _) => return list(invocation).await,
            (None, Some(device)) => device,
            (None, None) => return Err(usage("Give the device's ID or exact name.")),
        };
        if (self.action == Action::Automatic) != self.switch.is_some() {
            return Err(usage(
                "Give on or off with automatic only: anima device os-update <device> automatic on.",
            ));
        }
        match self.action {
            Action::History => history(invocation, &device).await,
            Action::Automatic => self.automatic(invocation, &device).await,
            _ => self.request(invocation, &device).await,
        }
    }

    /// Turns unattended activation of `device` on or off; the device restarts only inside its
    /// window and after its drain (OS5-A2).
    async fn automatic(self, invocation: &Invocation, device: &str) -> Result<(), Failure> {
        if self.confirm_restart
            || self.review_revision.is_some()
            || self.starts_at.is_some()
            || self.ends_at.is_some()
            || self.window_id.is_some()
        {
            return Err(usage(
                "The automatic switch takes no restart review or window.",
            ));
        }
        let hub = invocation.hub()?;
        let device_id = super::get::resolve(&hub, device).await?;
        let (action, word) = match self.switch {
            Some(Switch::Off) => (
                request_device_os_update::OsUpdateAction::AUTOMATIC_OFF,
                "off",
            ),
            _ => (request_device_os_update::OsUpdateAction::AUTOMATIC_ON, "on"),
        };
        let result = hub
            .run::<RequestDeviceOsUpdate>(request_device_os_update::Variables {
                device_id,
                action,
                confirmed: false,
                review_revision: None,
            })
            .await?;
        let value =
            serde_json::json!({"requested": result.request_device_os_update, "automatic": word});
        invocation.output.data(&value, |value| {
            let mut table = Table::record();
            table.pair("Automatic", word);
            table.pair("Requested", value["requested"].to_string());
            table
        })
    }

    async fn request(self, invocation: &Invocation, device: &str) -> Result<(), Failure> {
        if matches!(
            self.action,
            Action::Activate | Action::Rollback | Action::Schedule
        ) && (!self.confirm_restart || self.review_revision.is_none())
        {
            return Err(Failure::Usage {
                message: "Review the device's update status, then provide --confirm-restart and --review-revision.".to_owned(),
                hint: None,
            });
        }
        let hub = invocation.hub()?;
        let device_id = super::get::resolve(&hub, device).await?;
        let action = match self.action {
            Action::Status
            | Action::Schedule
            | Action::CancelWindow
            | Action::Automatic
            | Action::History => None,
            Action::Check => Some(request_device_os_update::OsUpdateAction::CHECK),
            Action::Download => Some(request_device_os_update::OsUpdateAction::DOWNLOAD),
            Action::Activate => Some(request_device_os_update::OsUpdateAction::ACTIVATE),
            Action::Rollback => Some(request_device_os_update::OsUpdateAction::ROLLBACK),
        };
        let value = if matches!(self.action, Action::Schedule | Action::CancelWindow)
            || self.starts_at.is_some()
            || self.ends_at.is_some()
            || self.window_id.is_some()
        {
            self.window(&hub, device_id).await?
        } else if let Some(action) = action {
            let result = hub
                .run::<RequestDeviceOsUpdate>(request_device_os_update::Variables {
                    device_id,
                    action,
                    confirmed: self.confirm_restart,
                    review_revision: self.review_revision,
                })
                .await?;
            serde_json::json!({"requested":result.request_device_os_update})
        } else {
            hub.run::<DeviceOsUpdate>(device_os_update::Variables { device_id })
                .await?
                .device_os_update
        };
        invocation.output.data(&value, |value| {
            let mut table = Table::record();
            table.pair("OS update", value.to_string());
            table
        })
    }
}

fn usage(message: &str) -> Failure {
    Failure::Usage {
        message: message.to_owned(),
        hint: None,
    }
}

/// `anima device os-update list`.
async fn list(invocation: &Invocation) -> Result<(), Failure> {
    let fleet = reports::fleet(&invocation.hub()?).await?;
    invocation.output.data(&fleet, reports::fleet_table)?;
    if let Some(oldest) = &fleet.oldest_release {
        invocation.output.note(&format!(
            "The fleet runs {} releases; the oldest is {oldest}.",
            fleet.releases
        ));
    }
    Ok(())
}

/// `anima device os-update <device> history`.
async fn history(invocation: &Invocation, device: &str) -> Result<(), Failure> {
    let hub = invocation.hub()?;
    let id = super::get::resolve(&hub, device).await?;
    let found = reports::history(&hub, id, reports::HISTORY_ENTRIES).await?;
    invocation.output.data(&found, reports::history_table)
}
