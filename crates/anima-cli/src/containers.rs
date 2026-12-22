//! `anima containers`: the containers of a device, read through the hub's SSH link (HOST-001,
//! HOST-013, HOST-017 to HOST-021, HOST-022, CMD-030), and the skip of one update (HOST-056).

pub mod actions;
pub mod apply;
pub mod check_file;
pub mod documents;
mod follow;
pub mod from_run;
pub mod inspect;
pub mod list;
pub mod logs;
pub mod networks;
pub mod projects;
pub mod skips;
pub mod storage;
pub(crate) mod summary;
pub mod updates;

use crate::failure::Failure;
use crate::invocation::Invocation;

#[derive(Debug, clap::Subcommand)]
pub enum ContainerCommand {
    /// List the containers of a device: name, state, image, ports, Compose project.
    #[command(visible_alias = "ls")]
    List(list::ListArgs),
    /// Print the last lines of the log of one container (needs a login, not an API key).
    Logs(logs::LogsArgs),
    /// Follow one exact container in an operator terminal, or check a request receipt.
    Follow(follow::FollowArgs),
    /// Show one container's details with a signed-in credential, or its ordinary inventory with --summary.
    Inspect(inspect::InspectArgs),
    #[command(flatten)]
    Control(actions::Command),
    #[command(flatten)]
    Apply(apply::Command),
    #[command(flatten)]
    Storage(storage::Command),
    /// List the networks of Docker on a device, with the containers on each.
    Networks(networks::NetworksArgs),
    /// List the Compose projects of a device: state, running count, and where Compose found
    /// the project (its folder and files on the device).
    Projects(projects::ProjectsArgs),
    /// Show for each container whether its public registry has a newer image for its tag.
    /// Anima updates nothing. A skipped update shows as skipped.
    Updates(updates::UpdatesArgs),
    #[command(flatten)]
    Skips(skips::Command),
    /// Check the syntax of a Compose file (`-` for standard input). No device is reached.
    /// It is a check of the syntax only: it does not say that a machine accepts the file.
    /// The exit status is 1 when the file has an error.
    CheckFile(check_file::CheckFileArgs),
    /// Change one `docker run` command into a Compose file: give the command after `--`,
    /// or on standard input. Nothing is run and no device is reached. The file goes to
    /// standard output and the notes to standard error.
    FromRun(from_run::FromRunArgs),
}

impl ContainerCommand {
    /// Runs the command.
    ///
    /// # Errors
    /// [`Failure`] for an unknown device or container, a device the hub cannot read, or a hub
    /// refusal.
    pub async fn run(self, invocation: &Invocation) -> Result<(), Failure> {
        match self {
            Self::List(args) => args.run(invocation).await,
            Self::Logs(args) => args.run(invocation).await,
            Self::Follow(args) => args.run(invocation).await,
            Self::Inspect(args) => args.run(invocation).await,
            Self::Control(command) => command.run(invocation).await,
            Self::Apply(command) => command.run(invocation).await,
            Self::Storage(command) => command.run(invocation).await,
            Self::Networks(args) => args.run(invocation).await,
            Self::Projects(args) => args.run(invocation).await,
            Self::Updates(args) => args.run(invocation).await,
            Self::Skips(command) => command.run(invocation).await,
            Self::CheckFile(args) => args.run(invocation).await,
            Self::FromRun(args) => args.run(invocation).await,
        }
    }
}
