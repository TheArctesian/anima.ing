//! `anima device`: the devices of the hub (CMD-002).

pub mod create;
pub mod credentials;
pub mod delete;
pub mod documents;
#[path = "devices/metrics/folders.rs"]
pub mod folders;
pub mod get;
pub mod list;
#[path = "devices/map/commands.rs"]
pub mod map;
pub mod metrics;
pub mod os_update;
pub mod saved;
pub mod screen_sharing;
pub mod settings;
pub mod test;
pub(crate) mod threshold;
pub mod trust;
pub mod update;
pub mod uptime;
pub mod wake;
pub mod watch;

use crate::failure::Failure;
use crate::invocation::Invocation;

#[derive(Debug, clap::Subcommand)]
pub enum DeviceCommand {
    /// Check, stage, activate or roll back a signed Anima OS update.
    OsUpdate(os_update::OsUpdateArgs),
    /// List devices, with filters and pages.
    List(list::ListArgs),
    /// Show pins, automatic positions, freshness and sharing settings.
    Map,
    /// Set the shared map group of one or more devices.
    Group(map::Group),
    /// Choose measured storage folders by ID, restore discovery or pause measurement.
    StorageFolders(folders::Folders),
    /// Replace the shared pin and category. Omitted settings revert to automatic.
    Placement(map::Placement),
    /// Remove pins together, keeping categories. Requires fresh automatic positions.
    ClearPins(map::ClearPins),
    /// Show one device by ID or exact name.
    Get(get::GetArgs),
    /// Add a device to a site.
    Create(Box<create::CreateArgs>),
    /// Change a device's name, address, tags or access settings.
    Update(Box<update::UpdateArgs>),
    /// Delete a device with its credentials, checks and history.
    Delete(delete::DeleteArgs),
    /// Send a Wake-on-LAN packet from the site's relay.
    Wake(wake::WakeArgs),
    /// Test whether the hub can reach a device and sign in.
    Test(test::TestArgs),
    /// Show a device's metric series.
    Metrics(metrics::MetricsArgs),
    /// Print each status change of the devices until interrupted.
    Watch(watch::status::WatchArgs),
    /// Show a device's uptime over a window.
    Uptime(uptime::UptimeArgs),
    /// Store or clear the credentials the hub signs in with.
    #[command(subcommand)]
    Credential(credentials::CredentialCommand),
    /// Accept a host key or certificate by its fingerprint.
    #[command(subcommand)]
    Trust(trust::TrustCommand),
    /// Set up VNC on a Linux device with a password that nobody types, or show the setup.
    #[command(subcommand)]
    ScreenSharing(screen_sharing::ScreenSharingCommand),
    /// Read disposable device thresholds and prepare exact operator handoffs.
    #[command(subcommand)]
    Threshold(threshold::ThresholdCommand),
}

impl DeviceCommand {
    /// Runs the command.
    ///
    /// # Errors
    /// [`Failure`] for a refusal, an unknown device or a missing token.
    pub async fn run(self, invocation: &Invocation) -> Result<(), Failure> {
        match self {
            Self::Credential(command) => command.run(invocation).await,
            Self::Trust(command) => command.run(invocation).await,
            Self::ScreenSharing(command) => command.run(invocation).await,
            Self::Threshold(command) => command.run(invocation).await,
            Self::StorageFolders(args) => args.run(invocation).await,
            Self::Map => map::read(invocation).await,
            Self::ClearPins(args) => args.run(invocation).await,
            Self::Placement(args) => args.run(invocation).await,
            Self::Group(args) => args.run(invocation).await,
            other => other.run_record(invocation).await,
        }
    }

    /// Runs a command on the device record, its state or its history.
    async fn run_record(self, invocation: &Invocation) -> Result<(), Failure> {
        match self {
            Self::OsUpdate(args) => args.run(invocation).await,
            Self::List(args) => args.run(invocation).await,
            Self::Get(args) => args.run(invocation).await,
            Self::Create(args) => args.run(invocation).await,
            Self::Update(args) => args.run(invocation).await,
            Self::Delete(args) => args.run(invocation).await,
            Self::Wake(args) => args.run(invocation).await,
            Self::Test(args) => args.run(invocation).await,
            Self::Metrics(args) => args.run(invocation).await,
            Self::Watch(args) => args.run(invocation).await,
            Self::Uptime(args) => args.run(invocation).await,
            Self::Map
            | Self::StorageFolders(_)
            | Self::Group(_)
            | Self::ClearPins(_)
            | Self::Placement(_)
            | Self::Credential(_)
            | Self::Trust(_)
            | Self::ScreenSharing(_)
            | Self::Threshold(_) => {
                unreachable!("run handles map and access commands")
            }
        }
    }
}
