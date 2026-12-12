//! `anima catalogue`: the catalogue of applications that ships with Anima (HOST-047, CMD-030), and
//! the GPU hardware profiles of Anima OS (AOS-051).

pub mod documents;
pub mod install;
pub mod list;
pub(crate) mod plan;
pub mod profiles;
pub mod show;

use crate::failure::Failure;
use crate::invocation::Invocation;

#[derive(Debug, clap::Subcommand)]
pub enum CatalogueCommand {
    /// List the entries of the catalogue: kind, tier (tested or generated), class (application
    /// or shell), version, marks, the day of the last test on a machine and the day of the last
    /// pin of the images.
    #[command(visible_alias = "ls")]
    List(list::ListArgs),
    /// Show one entry: its fields, its tier, class, streams and optional parts, the reason why
    /// the hub does not install it, the names of its environment variables and its Compose
    /// file.
    Show(show::ShowArgs),
    /// Read an advisory Catalogue plan for one exact machine. Queues no work.
    Plan(plan::Args),
    /// Ask the hub to install one entry on a device. The hub refuses today and says why; the
    /// exit status is 1.
    Install(install::InstallArgs),
    /// List the GPU hardware profiles of Anima OS: name, vendor, PCI vendor, the firmware
    /// folders and the graphics packages of each module of `os/profiles/`. For Anima OS only;
    /// nothing here changes a device.
    Profiles(profiles::ProfilesArgs),
}

impl CatalogueCommand {
    /// Runs the command.
    ///
    /// # Errors
    /// [`Failure`] for an unknown entry or device, the hub's refusal, or a refused install.
    pub async fn run(self, invocation: &Invocation) -> Result<(), Failure> {
        match self {
            Self::List(args) => args.run(invocation).await,
            Self::Show(args) => args.run(invocation).await,
            Self::Plan(args) => args.run(invocation).await,
            Self::Install(args) => args.run(invocation).await,
            Self::Profiles(args) => args.run(invocation).await,
        }
    }
}
