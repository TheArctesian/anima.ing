//! Builds of a project for signed-in project operators: a source image, or a desktop build
//! (R-809).
use graphql_client::GraphQLQuery;

mod desktop;
mod download;
mod image;
mod placement;
mod recovery;

use crate::{failure::Failure, invocation::Invocation, jobs::State, output::Table};

#[derive(GraphQLQuery)]
#[graphql(
    schema_path = "schema.graphql",
    query_path = "src/projects/queue_build.graphql",
    response_derives = "Debug, Serialize",
    skip_serializing_none
)]
struct SourceBuildQueue;

#[derive(GraphQLQuery)]
#[graphql(
    schema_path = "schema.graphql",
    query_path = "src/projects/build_status.graphql",
    response_derives = "Debug, Serialize"
)]
struct SourceBuildStatus;

#[derive(Debug, clap::Subcommand)]
pub enum BuildCommand {
    /// Queue a project's exact commit.
    // `--version` names the version of the desktop build here, not of `anima`.
    #[command(disable_version_flag = true)]
    Queue(QueueArgs),
    /// Look up a saved source request on the original Hub. Never submit work.
    Recover {
        /// Private request file from project build queue --save-request.
        file: std::path::PathBuf,
        /// Check up to this many times, one second apart. Stop at a terminal state.
        /// Repeat with the same file if still pending. A successful read does not mean the build succeeded.
        #[arg(long, default_value_t = 1, value_parser = clap::value_parser!(u16).range(1..=20))]
        checks: u16,
    },
    /// Verify a retained Linux image as the original operator. Source remains unproven.
    RetainedSummary {
        /// Private request file from `anima project build queue --save-request`.
        file: std::path::PathBuf,
    },
    /// List the work of one project, newest first, with the parameters of each build.
    ///
    /// For source images, build.strategy records the request. An auto value leaves the
    /// builder choice to the worker.
    List {
        /// A project ID from `anima project list --json`.
        project: String,
        #[arg(long)]
        state: Option<State>,
        #[arg(long, default_value_t = 50)]
        first: i64,
        #[arg(long)]
        after: Option<String>,
    },
    /// Read a previously queued source build.
    Status { id: String },
    /// Show the project's build pin and last reported node targets. Requires operator sign-in.
    ///
    /// For source images, match `project build queue --target` to a candidate.
    /// A listed node does not guarantee available capacity.
    Placement {
        /// A project ID from `anima project list --json`.
        project: String,
    },
    /// Pin the project's builds to an enrolled node.
    Pin { project: String, device: String },
    /// Clear the project's build node.
    Unpin { project: String },
    /// Save the verified OCI archive of one completed attempt.
    Download(download::DownloadArgs),
    /// Verify and show the exact runnable image of a completed build attempt.
    InspectImage(image::ImageArgs),
    /// Copy a confirmed image by digest to the hub's configured private registry.
    PublishImage(image::PublishArgs),
}

#[derive(Debug, clap::Args)]
pub struct QueueArgs {
    /// A repository ID from `anima project get --json`.
    repository: String,
    /// Save a new private intent before submitting a source build. Requires Hub recovery support.
    #[arg(long, value_name = "FILE")]
    save_request: Option<std::path::PathBuf>,
    /// Follow the acknowledged source job with up to 20 recovery reads, one second apart.
    /// Returns ID, state and attempt. If interrupted, use project build recover FILE.
    #[arg(long, requires = "save_request", value_parser = clap::value_parser!(u16).range(1..=20))]
    checks: Option<u16>,
    /// The full 40-digit Git commit.
    commit: String,
    /// What to build. A desktop build of a public repository gives back its log and the lines of
    /// `SHA256SUMS`, no file, and is not a release.
    #[arg(long, value_enum, default_value = "source-image")]
    recipe: Recipe,
    /// A source image: linux-x86_64 or linux-aarch64. A desktop build: linux-x86_64 or
    /// darwin-universal.
    #[arg(long, value_enum)]
    target: Target,
    /// Source image only. Auto uses Dockerfile at the build context root when present,
    /// otherwise Railpack. The build list reports the requested strategy. Selecting auto
    /// does not confirm that Railpack recognizes the project.
    #[arg(long, value_enum)]
    strategy: Option<Strategy>,
    /// Source image only: build memory, from 512 to 2048 MiB. The hub defaults to 2048.
    #[arg(long, value_parser = clap::value_parser!(u32).range(512..=2048))]
    memory_mib: Option<u32>,
    /// Desktop build only: the version of the program that the build makes, as 1.4.0.
    #[arg(long)]
    version: Option<String>,
    /// Desktop build only: a device ID; only that device gets the build.
    #[arg(long)]
    device: Option<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, clap::ValueEnum)]
enum Recipe {
    SourceImage,
    DesktopRelease,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, clap::ValueEnum)]
enum Target {
    #[value(name = "linux-x86_64")]
    X86_64,
    #[value(name = "linux-aarch64")]
    Aarch64,
    #[value(name = "darwin-universal")]
    DarwinUniversal,
}

#[derive(Clone, Copy, Debug, clap::ValueEnum)]
enum Strategy {
    Auto,
    Dockerfile,
    Railpack,
}

impl BuildCommand {
    /// Run a source build command against the hub.
    ///
    /// # Errors
    /// Returns a failure if the request, authentication or output fails.
    pub async fn run(self, invocation: &Invocation) -> Result<(), Failure> {
        match self {
            Self::Download(args) => args.run(invocation).await,
            Self::InspectImage(args) => args.run(invocation).await,
            Self::PublishImage(args) => args.run(invocation).await,
            Self::Queue(args) if args.recipe == Recipe::DesktopRelease => {
                desktop::queue(invocation, args.into_desktop()?).await
            }
            Self::RetainedSummary { file } => recovery::retained(invocation, &file).await,
            Self::Recover { file, checks } => recovery::lookup(invocation, &file, checks).await,
            Self::Queue(args) => args.run(invocation).await,
            Self::List {
                project,
                state,
                first,
                after,
            } => {
                let hub = invocation.hub()?;
                crate::jobs::list(invocation, &hub, (first, after, state), Some(project)).await
            }
            Self::Placement { project } => placement::show(invocation, project).await,
            Self::Pin { project, device } => {
                placement::set(invocation, project, Some(device)).await
            }
            Self::Unpin { project } => placement::set(invocation, project, None).await,
            Self::Status { id } => {
                let hub = invocation.hub()?;
                let result = hub
                    .run::<SourceBuildStatus>(source_build_status::Variables { id })
                    .await?;
                let status = result.source_build.ok_or_else(|| Failure::NotFound {
                    message: "No source build has that ID.".into(),
                    hint: None,
                })?;
                invocation.output.data(&status, |status| {
                    record(
                        &status.id,
                        &status.state,
                        status.attempt,
                        status.reason.as_deref(),
                    )
                })
            }
        }
    }
}

impl QueueArgs {
    fn into_desktop(self) -> Result<desktop::Wanted, Failure> {
        let usage = |message: &str| Failure::Usage {
            message: message.to_owned(),
            hint: None,
        };
        if self.save_request.is_some() {
            return Err(usage("--save-request is for source builds only."));
        }
        if self.strategy.is_some() || self.memory_mib.is_some() {
            return Err(usage(
                "--strategy and --memory-mib are for a source image only.",
            ));
        }
        let target = match self.target {
            Target::X86_64 => desktop::Target::LinuxX86_64,
            Target::DarwinUniversal => desktop::Target::DarwinUniversal,
            Target::Aarch64 => {
                return Err(usage(
                    "A desktop build is for linux-x86_64 or darwin-universal.",
                ));
            }
        };
        let version = self
            .version
            .ok_or_else(|| usage("A desktop build needs --version, as 1.4.0."))?;
        Ok(desktop::Wanted {
            repository: self.repository,
            commit: self.commit,
            target,
            version,
            device: self.device,
        })
    }

    async fn run(self, invocation: &Invocation) -> Result<(), Failure> {
        use source_build_queue::{
            SourceBuildInput, SourceBuildStrategy, SourceBuildTarget, Variables,
        };
        let usage = |message: &str| Failure::Usage {
            message: message.to_owned(),
            hint: None,
        };
        if self.commit == "0000000000000000000000000000000000000000" {
            return Err(usage("The all-zero Git ID does not identify a commit."));
        }
        if self.version.is_some() || self.device.is_some() {
            return Err(usage(
                "--version and --device are for a desktop build only.",
            ));
        }
        let target = match self.target {
            Target::X86_64 => SourceBuildTarget::LINUX_X86_64,
            Target::Aarch64 => SourceBuildTarget::LINUX_AARCH64,
            Target::DarwinUniversal => {
                return Err(usage(
                    "A source image is for linux-x86_64 or linux-aarch64.",
                ));
            }
        };
        let strategy = match self.strategy.unwrap_or(Strategy::Auto) {
            Strategy::Auto => SourceBuildStrategy::AUTO,
            Strategy::Dockerfile => SourceBuildStrategy::DOCKERFILE,
            Strategy::Railpack => SourceBuildStrategy::RAILPACK,
        };
        let hub = invocation.hub()?;
        let mut input = SourceBuildInput {
            request: None,
            repository: self.repository,
            commit: self.commit,
            target,
            strategy,
            memory_mib: self.memory_mib.map(i64::from),
        };
        let intent = match self.save_request {
            Some(path) => Some(recovery::save(&hub, &path, &mut input).await?),
            None => None,
        };
        let result = hub.run::<SourceBuildQueue>(Variables { input }).await;
        if let (Some(intent), Some(checks)) = (intent, self.checks) {
            let job = result.map_err(submission_error)?.queue_source_build;
            return recovery::follow(invocation, intent, checks, Some(job.id)).await;
        }
        let build = result?.queue_source_build;
        invocation.output.data(&build, |build| {
            record(
                &build.id,
                &build.state,
                build.attempt,
                build.reason.as_deref(),
            )
        })
    }
}

fn record(id: &str, state: &str, attempt: i64, reason: Option<&str>) -> Table {
    let mut table = Table::record();
    table.pair("ID", id);
    table.pair("State", state);
    table.pair("Attempt", attempt.to_string());
    if let Some(reason) = reason {
        table.pair("Reason", reason);
    }
    table
}

fn submission_error(error: crate::hub::HubError) -> Failure {
    use crate::hub::{Code, HubError};
    match error {
        HubError::Refused {
            code: Code::Internal | Code::Unavailable,
            ..
        }
        | HubError::Unreachable { .. }
        | HubError::Malformed { .. } => recovery::uncertain(),
        HubError::Refused { .. } | HubError::Setup => error.into(),
    }
}
