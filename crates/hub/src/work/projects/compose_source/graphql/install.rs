//! The install of an application from a repository: the ref becomes a commit, the file is read at
//! that commit, the apply is queued and the source is kept (R-760).

use async_graphql::{Context, Result};
use uuid::Uuid;

use super::{SourceInput, application, bad, entry, failed, parts, unread};
use crate::{
    api_errors::{ErrorCode, begin, coded, commit, internal},
    fleet::{credentials::Secret, events::Trail},
    ids::DeviceId,
    work::{
        containers::graphql::ApplicationApplyRequest,
        jobs::{self, ApplicationFiles, Queue},
        projects::{
            compose_source::{
                Error,
                applying::{self, Parts},
                environment,
                model::{Follow, Source},
                reading, store,
            },
            forge, on,
        },
    },
};

/// The commit `git_ref` names, and the branch when it names one.
async fn resolved(
    ctx: &Context<'_>,
    target: &forge::Target,
    git_ref: &str,
) -> Result<(String, Option<String>)> {
    if let Some(commit) = reading::commit(git_ref) {
        return Ok((commit, None));
    }
    if git_ref.is_empty() || git_ref.len() > 255 {
        return Err(bad(
            "ref",
            "Give a branch, or a commit of 40 hexadecimal digits.",
        ));
    }
    let head = reading::head(&forge::live(ctx)?, target, git_ref)
        .await
        .map_err(unread)?;
    Ok((head, Some(git_ref.to_owned())))
}

/// The path of a Compose file: never empty, never too long, never an environment file.
fn checked_path(path: &str) -> Result<()> {
    if path.is_empty() || path.len() > 1024 {
        return Err(bad("path", "Give the path of the Compose file."));
    }
    if reading::is_environment_file(path) {
        return Err(bad(
            "path",
            "Give the environment file here, not from the repository.",
        ));
    }
    Ok(())
}

pub(super) async fn from_repository(
    ctx: &Context<'_>,
    input: SourceInput,
    asker: jobs::Asker,
) -> Result<ApplicationApplyRequest> {
    on(ctx).await?;
    let target = forge::target(ctx, &input.repository).await?;
    let device = input
        .device_id
        .parse::<DeviceId>()
        .map_err(|_| bad("deviceId", "Choose a valid device."))?;
    if !input.pull && input.application_id.is_none() {
        return Err(bad(
            "applicationId",
            "An existing application is required to reuse images.",
        ));
    }
    checked_path(&input.path)?;
    let application = input
        .application_id
        .as_ref()
        .map_or_else(|| Ok(Uuid::now_v7()), application)?;
    let (at, branch) = resolved(ctx, &target, &input.git_ref).await?;
    if input.follow != Follow::Pinned && branch.is_none() {
        return Err(bad("follow", "Following needs a branch, not a commit."));
    }
    let fetched = reading::file_at(&forge::live(ctx)?, &target, (&input.path, &at))
        .await
        .map_err(unread)?;
    let parts = parts(ctx)?;
    let environment = input.environment_file.map(Secret::from);
    let source = Source {
        application,
        device,
        repository: target.repository,
        path: input.path,
        branch,
        follow: input.follow,
        variables: compose_rules::referenced(&fetched.text)
            .into_iter()
            .collect(),
        commit: at,
        pending: None,
        held: None,
        checked_at: None,
        problem: None,
        environment: environment
            .as_ref()
            .map(|file| environment::seal(parts.vault, (application, device), file))
            .transpose()
            .map_err(internal)?,
        pull: input.pull,
        keep: input.keep_previous,
        updated_at: parts.clock.now(),
    };
    let files = ApplicationFiles {
        compose: Secret::from(fetched.text),
        environment,
    };
    queued(ctx, (parts, asker), &source, (files, fetched.exact_path)).await
}

/// Queues the apply, then records its source with one audit entry.
async fn queued(
    ctx: &Context<'_>,
    (parts, asker): (Parts<'_>, jobs::Asker),
    source: &Source,
    (files, exact_path): (ApplicationFiles, bool),
) -> Result<ApplicationApplyRequest> {
    if let Some(known) = store::one(parts.db, source.application)
        .await
        .map_err(internal)?
        && known.device != source.device
        && applying::installed(parts.db, &known)
            .await
            .map_err(failed)?
    {
        return Err(coded(
            "The application belongs to another machine.",
            ErrorCode::Conflict,
        ));
    }
    let now = parts.clock.now();
    let queue = Queue {
        db: parts.db,
        bus: parts.bus,
    };
    let target = (source.application, source.device, source.pull, source.keep);
    let provenance = applying::provenance(source, &source.commit, exact_path);
    let job = jobs::enqueue_repository_apply(
        (queue, parts.vault),
        target,
        (files, provenance),
        (Some(asker.clone()), now),
    )
    .await
    .map_err(|error| failed(Error::Queue(error)))?;
    let mut tx = begin(ctx).await?;
    if !store::put(&mut tx, source, now).await.map_err(internal)? {
        return Err(coded(
            "The application belongs to another machine.",
            ErrorCode::Conflict,
        ));
    }
    let words = format!("was set from a repository, {}", source.follow.as_str());
    Trail::new(parts.bus, asker, now)
        .write(&mut tx, entry(source, &words))
        .await
        .map_err(internal)?;
    commit(tx).await?;
    job.try_into().map_err(internal)
}
