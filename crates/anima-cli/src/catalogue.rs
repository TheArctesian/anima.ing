//! `anima catalogue`: the catalogue of applications that ships with Anima (HOST-047, CMD-030), the
//! updates that it offers the applications installed from it (tasks H317 and H320), and the GPU
//! hardware profiles of Anima OS (AOS-051).

pub mod cloud;
pub mod documents;
pub mod install;
pub mod list;
pub(crate) mod overrides;
pub(crate) mod plan;
pub mod profiles;
pub mod show;
pub mod updates;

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
    /// Show where an entry can run in the cloud when no machine can: your hardware, then a
    /// connected cloud account, then Anima Cloud when the licence allows paid hosting. Needs
    /// `anima billing login`. Orders nothing.
    Cloud(cloud::CloudArgs),
    /// Read a Catalogue plan or compare port fit on up to eight machines. Queues no work.
    Plan(plan::Args),
    /// Prepare a typed override plan for exact operator review.
    Apply(overrides::ApplyArgs),
    /// Read this credential's exact override request and its scoped result.
    OverrideStatus(overrides::StatusArgs),
    /// Install one entry on a device with operator authority, or prepare its default install for review.
    Install(install::InstallArgs),
    /// List the GPU hardware profiles of Anima OS: name, vendor, PCI vendor, the firmware
    /// folders and the graphics packages of each module of `os/profiles/`. For Anima OS only;
    /// nothing here changes a device.
    Profiles(profiles::ProfilesArgs),
    /// List the applications installed on a device from the catalogue, each with its state:
    /// up to date, an update, a skipped update, or left the catalogue. Changes nothing.
    Updates(updates::UpdatesArgs),
    /// Show the version notes and the change of the recipe files (the Compose file and
    /// environment.example) of the update of one application. Never the environment file.
    Diff(updates::DiffArgs),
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
            Self::Cloud(args) => args.run(invocation).await,
            Self::Plan(args) => args.run(invocation).await,
            Self::Apply(args) => args.run(invocation).await,
            Self::OverrideStatus(args) => args.run(invocation).await,
            Self::Install(args) => args.run(invocation).await,
            Self::Profiles(args) => args.run(invocation).await,
            Self::Updates(args) => args.run(invocation).await,
            Self::Diff(args) => args.run(invocation).await,
        }
    }
}
