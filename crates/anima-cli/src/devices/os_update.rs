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

#[derive(Clone, Copy, Debug, Default, clap::ValueEnum)]
pub enum Action {
    #[default]
    Status,
    Check,
    Download,
    Activate,
    Rollback,
    Schedule,
    CancelWindow,
}

#[derive(Debug, clap::Args)]
pub struct OsUpdateArgs {
    /// The device's ID or exact name.
    device: String,
    #[arg(value_enum, default_value = "status")]
    action: Action,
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
        let device_id = super::get::resolve(&hub, &self.device).await?;
        let action = match self.action {
            Action::Status | Action::Schedule | Action::CancelWindow => None,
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
