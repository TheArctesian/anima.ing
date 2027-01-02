use crate::failure::Failure;
use crate::invocation::Invocation;
use crate::{
    agents, applications, capabilities, catalogue, checks, compute, containers, daemons, devices,
    domains, hosting, jobs, link, maintenance, model_gateway, model_library, problems, routes,
    sessions, sites, tags, updates, voice, web_interfaces,
};

#[derive(Debug, clap::Subcommand)]
pub enum FleetCommand {
    /// Work assigned by the hub.
    Job {
        #[command(subcommand)]
        command: jobs::JobCommand,
    },
    /// Devices (list, get, create, update, delete, wake, test, metrics, uptime, credential, trust).
    Device {
        #[command(subcommand)]
        command: devices::DeviceCommand,
    },
    /// The problems of devices (brief).
    Problem {
        #[command(subcommand)]
        command: problems::ProblemCommand,
    },
    /// Sites (list, create, set-wake-relay).
    Site {
        #[command(subcommand)]
        command: sites::SiteCommand,
    },
    /// Tags (list).
    Tag {
        #[command(subcommand)]
        command: tags::TagCommand,
    },
    /// Web interfaces of devices (list, create, update, delete, suggestion, accept-certificate).
    Web {
        #[command(subcommand)]
        command: web_interfaces::WebCommand,
    },
    /// The model library (list, show, add, alias, source) and the copies on the machines (pull, remove, copies).
    Model {
        #[command(subcommand)]
        command: model_library::ModelCommand,
    },
    /// Providers of cloud models, connected with your keys (list, connect, models, offer, disconnect).
    Gateway {
        #[command(subcommand)]
        command: model_gateway::GatewayCommand,
    },
    /// Metrics daemons (status, enrol, revoke, need).
    Daemon {
        #[command(subcommand)]
        command: daemons::DaemonCommand,
    },
    /// Daemon updates and rollouts (status, start, pause, continue, stop, rollback, hold, try-again, set).
    Update {
        #[command(subcommand)]
        command: updates::UpdateCommand,
    },
    /// What devices can run: their tools and build targets (list).
    Capability {
        #[command(subcommand)]
        command: capabilities::CapabilityCommand,
    },
    /// Model compute on the devices: the device policy of each node (policy show, policy set).
    Compute {
        #[command(subcommand)]
        command: compute::ComputeCommand,
    },
    /// Code sessions on this computer and managed `AnimaOS` nodes.
    #[command(name = "code", visible_alias = "agents")]
    Agents {
        #[command(subcommand)]
        command: agents::AgentCommand,
    },
    /// The Docker containers of a device (list, projects, logs, inspect, images, volumes, networks, updates),
    /// and the text of a Compose file (check-file, from-run).
    Containers {
        #[command(subcommand)]
        command: containers::ContainerCommand,
    },
    /// Inventory of observed applications and their distinct container groups (list, show).
    Application {
        #[command(subcommand)]
        command: applications::ApplicationCommand,
    },
    /// The catalogue of applications that ships with Anima (list, show, install).
    Catalogue {
        #[command(subcommand)]
        command: catalogue::CatalogueCommand,
    },
    /// Prepare Hosting requests for an operator and follow their status.
    Hosting {
        #[command(subcommand)]
        command: hosting::HostingCommand,
    },
    /// Public names of applications, served by the hub (list, show, add, check, remove).
    Route {
        #[command(subcommand)]
        command: routes::RouteCommand,
    },
    /// Your domains and their DNS records (list, records, account, change), and manual connections.
    Domain {
        #[command(subcommand)]
        command: domains::DomainCommand,
    },
    /// Checks (list, get, create, update, delete, pause, resume, heartbeats, defaults, notifications).
    Check {
        #[command(subcommand)]
        command: checks::CheckCommand,
    },
    /// Maintenance windows (list, create, update, delete, start, stop).
    Maintenance {
        #[command(subcommand)]
        command: maintenance::MaintenanceCommand,
    },
    /// Devices of the hub's link (devices, invite, revoke).
    Link {
        #[command(subcommand)]
        command: link::LinkCommand,
    },
    /// Voice control on this computer (models).
    Voice {
        #[command(subcommand)]
        command: voice::VoiceCommand,
    },
    /// Remote sessions (list, end).
    Session {
        #[command(subcommand)]
        command: sessions::SessionCommand,
    },
    /// A terminal on a device through the hub (login token only).
    Ssh(sessions::terminal::SshArgs),
    /// Files on a device through the hub (ls, get, put; login token only).
    Files {
        #[command(subcommand)]
        command: sessions::files::FilesCommand,
    },
}

impl FleetCommand {
    #[expect(
        clippy::cognitive_complexity,
        reason = "a flat dispatch with one arm for each noun"
    )]
    pub async fn run(self, invocation: &Invocation) -> Result<(), Failure> {
        match self {
            Self::Job { command } => command.run(invocation).await,
            Self::Device { command } => command.run(invocation).await,
            Self::Problem { command } => command.run(invocation).await,
            Self::Site { command } => command.run(invocation).await,
            Self::Tag { command } => command.run(invocation).await,
            Self::Web { command } => command.run(invocation).await,
            Self::Model { command } => command.run(invocation).await,
            Self::Gateway { command } => command.run(invocation).await,
            Self::Daemon { command } => command.run(invocation).await,
            Self::Update { command } => command.run(invocation).await,
            Self::Capability { command } => command.run(invocation).await,
            Self::Compute { command } => command.run(invocation).await,
            Self::Agents { command } => command.run(invocation).await,
            Self::Containers { command } => command.run(invocation).await,
            Self::Application { command } => command.run(invocation).await,
            Self::Catalogue { command } => command.run(invocation).await,
            Self::Hosting { command } => command.run(invocation).await,
            Self::Route { command } => command.run(invocation).await,
            Self::Domain { command } => command.run(invocation).await,
            Self::Check { command } => command.run(invocation).await,
            Self::Maintenance { command } => command.run(invocation).await,
            Self::Link { command } => command.run(invocation).await,
            Self::Voice { command } => command.run(invocation).await,
            Self::Session { command } => command.run(invocation).await,
            Self::Ssh(args) => args.run(invocation).await,
            Self::Files { command } => command.run(invocation).await,
        }
    }
}
