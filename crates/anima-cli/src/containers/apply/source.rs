//! The Compose file of an application from a repository of a project (HOST-039): queue it at the
//! commit a ref names, show where it comes from, choose how it follows its branch, and apply a
//! commit that waits. The hub reads the file; no text of it comes back here.
use zeroize::Zeroize as _;

use crate::{
    devices::{credentials::input::send_wiping, get::resolve as device},
    failure::Failure,
    hub::Hub,
    invocation::Invocation,
    output::Table,
    projects::repository::resolve as repository,
};

use super::super::documents::{
    ApplicationSourceRead, ApplyPendingSource, QueueApplicationApplyFromRepository,
    SetApplicationFollow, application_source_read, apply_pending_source,
    queue_application_apply_from_repository as from_repository, set_application_follow,
};
use super::{Apply, LARGEST_ENVIRONMENT, record, text};

mod applied;
pub(crate) use applied::read as read_applied;

const AUTO_WARNING: &str = "AUTO applies each new commit of the branch without a person. Anyone who can push to the branch controls what this machine runs. A force-push, a refused rule or a new variable still waits for you.";

/// How an application follows the branch it was installed from.
#[derive(Clone, Copy, Debug, clap::ValueEnum)]
pub enum Follow {
    /// Stay pinned to the last queued commit.
    Pinned,
    /// Record a new commit; the operator applies it.
    Review,
    /// Apply a new commit that passes the checks.
    Auto,
}

impl Follow {
    fn hub<T: From<Self>>(self) -> T {
        T::from(self)
    }
}

impl From<Follow> for from_repository::ApplicationFollow {
    fn from(follow: Follow) -> Self {
        match follow {
            Follow::Pinned => Self::PINNED,
            Follow::Review => Self::REVIEW,
            Follow::Auto => Self::AUTO,
        }
    }
}

impl From<Follow> for set_application_follow::ApplicationFollow {
    fn from(follow: Follow) -> Self {
        match follow {
            Follow::Pinned => Self::PINNED,
            Follow::Review => Self::REVIEW,
            Follow::Auto => Self::AUTO,
        }
    }
}

#[derive(Debug, clap::Args)]
pub struct Show {
    /// The application ID.
    application: String,
    /// Read the applied commit for this exact machine ID.
    #[arg(long, value_name = "UUID")]
    device: Option<String>,
}

#[derive(Debug, clap::Args)]
pub struct SetFollow {
    /// The application ID.
    application: String,
    /// pinned, review or auto.
    #[arg(value_enum)]
    follow: Follow,
}

#[derive(Debug, clap::Args)]
pub struct Pending {
    /// The application ID.
    application: String,
}

/// Queue the apply of the file at the commit that `--ref` names, and keep where it came from.
///
/// # Errors
/// Invalid device, repository or environment file, or a refusal from the hub.
pub(super) async fn apply_from(
    args: Apply,
    invocation: &Invocation,
    hub: &Hub,
) -> Result<(), Failure> {
    let (Some(from), Some(git_ref)) = (args.from.as_deref(), args.reference.clone()) else {
        return Err(Failure::Usage {
            message: "--from needs --ref with a branch name or a 40-digit commit.".to_owned(),
            hint: None,
        });
    };
    let follow = args.follow.unwrap_or(Follow::Pinned);
    if matches!(follow, Follow::Auto) {
        invocation.output.message(AUTO_WARNING);
    }
    let environment = args
        .env_file
        .as_deref()
        .map(|path| {
            text(
                invocation,
                path,
                "the environment file",
                LARGEST_ENVIRONMENT,
            )
        })
        .transpose()?;
    let input = from_repository::ApplicationSourceInput {
        device_id: device(hub, &args.device).await?,
        application_id: args.application.clone(),
        repository: repository(hub, from).await?,
        path: args.compose_file.to_string_lossy().into_owned(),
        ref_: git_ref,
        follow: follow.hub(),
        environment_file: environment.as_deref().map(ToString::to_string),
        pull: !args.no_pull,
        keep_previous: !args.discard_previous,
    };
    let answer = send_wiping::<QueueApplicationApplyFromRepository>(
        hub,
        from_repository::Variables { input },
        |variables| {
            if let Some(file) = variables.input.environment_file.as_mut() {
                file.zeroize();
            }
        },
    )
    .await?
    .queue_application_apply_from_repository;
    invocation.output.data(&answer, |value| {
        record(
            (
                &value.id,
                &value.application_id,
                &value.device_id,
                &value.state,
            ),
            (value.reason.as_deref(), value.health.as_deref()),
        )
    })
}

/// Read where an application's Compose file comes from; `None` when it was not installed from a
/// repository. No file text is read.
///
/// # Errors
/// A refusal from the hub.
pub async fn read(
    hub: &Hub,
    application_id: String,
) -> Result<Option<application_source_read::ApplicationSourceReadApplicationSource>, Failure> {
    Ok(hub
        .run::<ApplicationSourceRead>(application_source_read::Variables { application_id })
        .await?
        .application_source)
}

impl Show {
    /// Print where the application's Compose file comes from.
    ///
    /// # Errors
    /// No source for that application, or a refusal from the hub.
    pub async fn run(self, invocation: &Invocation) -> Result<(), Failure> {
        if let Some(device) = self.device {
            return applied::show(invocation, (self.application, device)).await;
        }
        let source = read(&invocation.hub()?, self.application)
            .await?
            .ok_or_else(|| Failure::NotFound {
                message: "That application was not installed from a repository.".to_owned(),
                hint: None,
            })?;
        invocation.output.data(&source, |value| {
            source_table(&Shown {
                repository: &value.repository,
                path: &value.path,
                branch: value.branch.as_deref(),
                commit: &value.commit,
                follow: &format!("{:?}", value.follow),
                checked_at: value.checked_at.as_deref(),
                pending: value.pending.as_deref(),
                held: value.held.as_deref(),
                problem: value.problem.as_deref(),
            })
        })
    }
}

impl SetFollow {
    /// Change how the application follows its branch (needs a login).
    ///
    /// # Errors
    /// The source has no branch, or a refusal from the hub.
    pub async fn run(self, invocation: &Invocation) -> Result<(), Failure> {
        if matches!(self.follow, Follow::Auto) {
            invocation.output.message(AUTO_WARNING);
        }
        let variables = set_application_follow::Variables {
            application_id: self.application,
            follow: self.follow.hub(),
        };
        let source = invocation
            .hub()?
            .run::<SetApplicationFollow>(variables)
            .await?
            .set_application_follow;
        invocation.output.data(&source, |value| {
            source_table(&Shown {
                repository: &value.repository,
                path: &value.path,
                branch: value.branch.as_deref(),
                commit: &value.commit,
                follow: &format!("{:?}", value.follow),
                checked_at: value.checked_at.as_deref(),
                pending: value.pending.as_deref(),
                held: value.held.as_deref(),
                problem: value.problem.as_deref(),
            })
        })
    }
}

impl Pending {
    /// Queue the commit pending when the Hub reads the request (needs a login).
    ///
    /// # Errors
    /// No commit waits, or a refusal from the hub.
    pub async fn run(self, invocation: &Invocation) -> Result<(), Failure> {
        let variables = apply_pending_source::Variables {
            application_id: self.application,
        };
        let answer = invocation
            .hub()?
            .run::<ApplyPendingSource>(variables)
            .await?
            .apply_pending_source;
        invocation.output.data(&answer, |value| {
            record(
                (
                    &value.id,
                    &value.application_id,
                    &value.device_id,
                    &value.state,
                ),
                (value.reason.as_deref(), value.health.as_deref()),
            )
        })
    }
}

struct Shown<'a> {
    repository: &'a str,
    path: &'a str,
    branch: Option<&'a str>,
    commit: &'a str,
    follow: &'a str,
    checked_at: Option<&'a str>,
    pending: Option<&'a str>,
    held: Option<&'a str>,
    problem: Option<&'a str>,
}

fn source_table(shown: &Shown<'_>) -> Table {
    let mut table = Table::record();
    table.pair("Repository ID", shown.repository);
    table.pair("Path", shown.path);
    table.pair("Branch", shown.branch.unwrap_or("-"));
    table.pair("Last queued commit", shown.commit);
    table.pair("Follow", shown.follow);
    table.pair(
        "Last recorded source check",
        shown.checked_at.unwrap_or("None"),
    );
    if let Some(pending) = shown.pending {
        table.pair("Waiting commit", pending);
    }
    if let Some(held) = shown.held {
        table.pair("Held", held);
    }
    if let Some(problem) = shown.problem {
        table.pair("Problem", problem);
    }
    if shown.pending.is_some() && shown.problem.is_some() {
        table.pair(
            "Pending observation",
            "Retained from an earlier observation",
        );
    }
    table
}
