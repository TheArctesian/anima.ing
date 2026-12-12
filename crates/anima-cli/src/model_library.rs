//! `anima model`: the model library of the hub (LIBM-001 to LIBM-008, SEL-003, SEL-005), and
//! the copies on the machines (`crate::model_copies`) and the fit of the variants on them
//! (`crate::model_fits`).

pub mod add;
pub mod alias;
pub mod documents;
pub mod endpoint;
pub mod held_key;
pub mod key;
pub mod list;
pub mod show;
pub mod source;

use crate::failure::Failure;
use crate::invocation::Invocation;

#[derive(Debug, clap::Subcommand)]
pub enum ModelCommand {
    /// List the models of the library with their variants.
    List(list::ListArgs),
    /// Show one model by its name, alias or name:tag, with its files and SHA-256 values.
    Show(show::ShowArgs),
    /// Read model-address catalogue evidence for an exact machine and model.
    Endpoint(endpoint::EndpointArgs),
    /// Read a Hugging Face repository of an approved organisation into the library.
    Add(add::AddArgs),
    /// Search Hugging Face: the approved organisations, or with --community each owner.
    Search(crate::model_search::SearchArgs),
    /// List the featured repositories of Anima.
    Featured(crate::model_search::FeaturedArgs),
    /// Show or set whether a search can look at each owner of Hugging Face (off by default).
    Community(crate::model_search::CommunityArgs),
    /// Point an alias, such as coder, at a model.
    Alias(alias::AliasArgs),
    /// The model key of the model address (show, rotate, revoke).
    #[command(subcommand)]
    Key(key::KeyCommand),
    /// Register, run or revoke the local model address.
    #[cfg(any(target_os = "linux", target_os = "macos"))]
    #[command(subcommand)]
    Address(crate::model_address::AddressCommand),
    /// The approved organisations of the sources (list, add, mode).
    #[command(subcommand)]
    Source(source::SourceCommand),
    /// Pull a variant name:tag to a machine: it downloads and verifies the files.
    Pull(crate::model_copies::PullArgs),
    /// Remove the copy of a variant from a machine.
    Remove(crate::model_copies::RemoveArgs),
    /// List the copies on the machines, with their state and the progress of a pull.
    Copies(crate::model_copies::CopiesArgs),
    /// List the models that the machines found where Ollama, LM Studio or Hugging Face keeps them.
    Found(crate::model_copies::FoundArgs),
    /// Ask a machine to read its found models again.
    Find(crate::model_copies::FindArgs),
    /// Use a found model where it is: the machine checks its files at each load.
    Use(crate::model_copies::UseArgs),
    /// Whether each variant fits each machine: on its GPU, partly in its system memory, or on
    /// its CPU, and at which context.
    Fit(crate::model_fits::FitArgs),
    /// Pin a copy: its machine keeps it loaded, and loads it again when it gets the memory back.
    Pin(crate::model_copies::KeepArgs),
    /// Unpin a copy: its machine unloads it after its idle seconds with no use.
    Unpin(crate::model_copies::KeepArgs),
    /// Validate a loaded copy: its machine sends a fixed request and the hub records the answer.
    Validate(crate::model_copies::ValidateArgs),
    /// List the combinations of a variant, a runtime and a machine, with their state.
    Combinations(crate::model_copies::CombinationsArgs),
}

impl ModelCommand {
    /// Runs the command.
    ///
    /// # Errors
    /// [`Failure`] for a refusal, an unknown model, or a missing token.
    pub async fn run(self, invocation: &Invocation) -> Result<(), Failure> {
        match self {
            Self::List(args) => args.run(invocation).await,
            Self::Show(args) => args.run(invocation).await,
            Self::Endpoint(args) => args.run(invocation).await,
            Self::Add(args) => args.run(invocation).await,
            Self::Alias(args) => args.run(invocation).await,
            Self::Search(args) => args.run(invocation).await,
            Self::Featured(args) => args.run(invocation).await,
            Self::Community(args) => args.run(invocation).await,
            Self::Key(command) => command.run(invocation).await,
            #[cfg(any(target_os = "linux", target_os = "macos"))]
            Self::Address(command) => command.run(invocation).await,
            Self::Source(command) => command.run(invocation).await,
            Self::Fit(args) => args.run(invocation).await,
            copies => copies.run_on_copies(invocation).await,
        }
    }

    /// Runs a command of the copies on the machines (`crate::model_copies`).
    async fn run_on_copies(self, invocation: &Invocation) -> Result<(), Failure> {
        match self {
            Self::Pull(args) => args.run(invocation).await,
            Self::Remove(args) => args.run(invocation).await,
            Self::Copies(args) => args.run(invocation).await,
            Self::Found(args) => args.run(invocation).await,
            Self::Find(args) => args.run(invocation).await,
            Self::Use(args) => args.run(invocation).await,
            Self::Pin(args) => args.run(invocation, true).await,
            Self::Unpin(args) => args.run(invocation, false).await,
            Self::Validate(args) => args.run(invocation).await,
            Self::Combinations(args) => args.run(invocation).await,
            #[cfg(any(target_os = "linux", target_os = "macos"))]
            Self::Address(_) => unreachable!("run gives the model address commands"),
            Self::List(_)
            | Self::Show(_)
            | Self::Endpoint(_)
            | Self::Add(_)
            | Self::Alias(_)
            | Self::Key(_)
            | Self::Source(_)
            | Self::Fit(_)
            | Self::Search(_)
            | Self::Featured(_)
            | Self::Community(_) => unreachable!("run gives the commands of the library"),
        }
    }
}

/// A size in bytes as GiB with one decimal, for a table.
#[must_use]
pub fn gib(bytes: f64) -> String {
    format!("{:.1} GiB", bytes / 1_073_741_824.0)
}
