//! A desktop build of a project (`queueProjectBuild`, R-NEW-a2build). It gives back no file and
//! is not a release.

use crate::{
    failure::Failure,
    hub::{Hub, HubError},
    invocation::Invocation,
    jobs::documents::{ProjectBuildQueue, project_build_queue},
    output::Table,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Target {
    LinuxX86_64,
    DarwinUniversal,
}

/// What the person asked for, checked for its form by the command.
#[derive(Debug)]
pub(super) struct Wanted {
    pub repository: String,
    pub commit: String,
    pub target: Target,
    pub version: String,
    pub device: Option<String>,
}

/// Queues the build with one request ID. When the hub did not answer, it sends the same request
/// ID once more, so that the hub returns the job of the first try and makes no second one.
///
/// # Errors
/// If sign-in, the hub request or output fails.
pub(super) async fn queue(invocation: &Invocation, wanted: Wanted) -> Result<(), Failure> {
    let hub = invocation.hub()?;
    let request = uuid::Uuid::now_v7().to_string();
    let job = match send(&hub, &request, &wanted).await {
        Err(HubError::Unreachable { .. }) => send(&hub, &request, &wanted).await?,
        other => other?,
    };
    invocation.output.data(&job, record)
}

async fn send(
    hub: &Hub,
    request: &str,
    wanted: &Wanted,
) -> Result<project_build_queue::JobView, HubError> {
    use project_build_queue::{BuildRecipe, BuildTarget, ProjectRecipeBuildInput, Variables};
    let target = match wanted.target {
        Target::LinuxX86_64 => BuildTarget::LINUX_X86_64,
        Target::DarwinUniversal => BuildTarget::DARWIN_UNIVERSAL,
    };
    let variables = Variables {
        input: ProjectRecipeBuildInput {
            request: request.to_owned(),
            repository: wanted.repository.clone(),
            recipe: BuildRecipe::DESKTOP_RELEASE,
            commit: wanted.commit.clone(),
            target,
            version: wanted.version.clone(),
            device_id: wanted.device.clone(),
        },
    };
    Ok(hub
        .run::<ProjectBuildQueue>(variables)
        .await?
        .queue_project_build)
}

fn record(job: &project_build_queue::JobView) -> Table {
    let mut table = Table::record();
    table.pair("ID", job.id.as_str());
    let state = serde_json::to_value(&job.state).unwrap_or_default();
    table.pair(
        "State",
        state.as_str().unwrap_or_default().to_ascii_lowercase(),
    );
    if let Some(build) = &job.build {
        table.pair("Recipe", build.recipe.as_str());
        table.pair("Target", build.target.as_str());
        table.pair("Commit", build.commit.as_str());
        if let Some(version) = &build.version {
            table.pair("Version", version.as_str());
        }
    }
    if let Some(reason) = &job.reason {
        table.pair("Reason", reason.as_str());
    }
    table
}
