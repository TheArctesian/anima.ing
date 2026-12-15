//! A build of a project from a recipe of K10 Section 6.1, the desktop release first
//! (R-809; PRO-031, PRO-032, PRO-034).
#![expect(
    clippy::unused_async_trait_impl,
    reason = "the async-graphql Enum derive generates async trait impls"
)]

use std::sync::Arc;

use async_graphql::{Context, Enum, ID, InputObject, Object, Result};
use daemon_core::wire::{Limits, WorkArchitecture, WorkKind, WorkOs, WorkRepository, WorkType};
use serde_json::json;
use source_exchange::{CommitSha, RepositoryName};

use super::super::forge::{self, BuildVisibility, Target};
use crate::{
    api_errors::{ErrorCode, FieldError, coded, internal, invalid, pool, schema_dependency},
    clock::Clock,
    fleet::{
        access::{Authenticated, operator_only},
        builds::{Target as BuildTarget, Version},
        events::{ActorKind, Bus, ClientAddr},
    },
    ids::DeviceId,
    work::jobs::{self, NewJob, Queue, SourceSubmission, graphql::WorkJob},
};

const GIB: u64 = 1024 * 1024 * 1024;

/// A recipe that `queueProjectBuild` can queue.
#[derive(Clone, Copy, Enum, PartialEq, Eq)]
enum BuildRecipe {
    DesktopRelease,
}

#[derive(InputObject)]
pub(super) struct ProjectRecipeBuildInput {
    request: ID,
    repository: ID,
    recipe: BuildRecipe,
    commit: String,
    target: BuildTarget,
    version: String,
    device_id: Option<ID>,
}

/// What the input says, checked before the hub reads the repository or GitHub.
struct Wanted {
    request: uuid::Uuid,
    commit: CommitSha,
    target: BuildTarget,
    version: Version,
    machine: Option<DeviceId>,
}

#[derive(Default)]
pub(super) struct Mutation;

#[Object(name = "ProjectRecipeBuildMutation")]
impl Mutation {
    /// Person login only, never an API key (R-809).
    #[graphql(guard = "Authenticated")]
    async fn queue_project_build(
        &self,
        ctx: &Context<'_>,
        input: ProjectRecipeBuildInput,
    ) -> Result<WorkJob> {
        let identity = operator_only(ctx, "queueProjectBuild")?;
        let actor = identity
            .operator()
            .filter(|actor| actor.actor.kind() == ActorKind::User)
            .ok_or_else(|| {
                coded(
                    "A signed-in operator must queue this build.",
                    ErrorCode::Forbidden,
                )
            })?;
        let wanted = checked(&input)?;
        let target = forge::target(ctx, &input.repository).await?;
        let job = job(&target, &wanted)?;
        let queue = Queue {
            db: pool(ctx)?,
            bus: schema_dependency::<Bus>(ctx)?,
        };
        let replay = jobs::submitted(queue, wanted.request)
            .await
            .map_err(internal)?;
        if !replay && !forge::on_default_branch(ctx, &target, wanted.commit.as_str()).await? {
            return Err(coded(
                "The commit is not on the default branch of the repository.",
                ErrorCode::Conflict,
            ));
        }
        let source = SourceSubmission {
            request: wanted.request,
            repository: target.repository,
            checkout: None,
            public_identity: None,
            replay,
        };
        let asker = (actor.clone(), *schema_dependency::<ClientAddr>(ctx)?);
        let now = schema_dependency::<Arc<dyn Clock>>(ctx)?.now();
        let queued = jobs::enqueue_source(queue, (job, source), asker, now)
            .await
            .map_err(|error| match error {
                jobs::Error::NoFit(_) | jobs::Error::Invalid(_) => {
                    coded(error.to_string(), ErrorCode::Conflict)
                }
                other => internal(other),
            })?;
        jobs::graphql::work_job(queue.db, queued).await
    }
}

fn checked(input: &ProjectRecipeBuildInput) -> Result<Wanted> {
    let BuildRecipe::DesktopRelease = input.recipe;
    let mut errors = Vec::new();
    let request = input
        .request
        .parse::<uuid::Uuid>()
        .ok()
        .filter(|id| !id.is_nil());
    if request.is_none() {
        errors.push(FieldError::new(
            "request",
            "Choose a nonempty build request identity.",
        ));
    }
    let commit = CommitSha::parse(&input.commit).ok();
    if commit.is_none() {
        errors.push(FieldError::new(
            "commit",
            "Use a full 40-digit hexadecimal commit.",
        ));
    }
    if input.target == BuildTarget::WindowsX86_64 {
        errors.push(FieldError::new(
            "target",
            "Choose Linux x86-64 or macOS universal.",
        ));
    }
    let version = input.version.parse::<Version>().ok();
    if version.is_none() {
        errors.push(FieldError::new(
            "version",
            "Use a version of three numbers, as 1.4.0.",
        ));
    }
    let machine = match &input.device_id {
        Some(id) => {
            let parsed = id.parse::<DeviceId>().ok();
            if parsed.is_none() {
                errors.push(FieldError::new("deviceId", "Choose a valid device ID."));
            }
            parsed
        }
        None => None,
    };
    match (request, commit, version) {
        (Some(request), Some(commit), Some(version)) if errors.is_empty() => Ok(Wanted {
            request,
            commit,
            target: input.target,
            version,
            machine,
        }),
        _ => Err(invalid(&errors)),
    }
}

fn job(target: &Target, wanted: &Wanted) -> Result<NewJob> {
    if target.build_visibility != BuildVisibility::Public {
        return Err(coded(
            "A desktop build needs an active public repository.",
            ErrorCode::Conflict,
        ));
    }
    let name = RepositoryName::parse(&target.name).map_err(internal)?;
    let (kind, os, architecture) = match wanted.target {
        BuildTarget::LinuxX86_64 => (WorkKind::Container, WorkOs::Linux, WorkArchitecture::X86_64),
        BuildTarget::DarwinUniversal => {
            (WorkKind::Native, WorkOs::Macos, WorkArchitecture::Aarch64)
        }
        BuildTarget::WindowsX86_64 => {
            return Err(invalid(&[FieldError::new(
                "target",
                "Choose Linux x86-64 or macOS universal.",
            )]));
        }
    };
    Ok(NewJob {
        work_type: WorkType::Build,
        kind,
        os: Some(os),
        architecture: Some(architecture),
        project: Some(target.project),
        target: jobs::Target::Repository(WorkRepository {
            forge: "github".into(),
            owner: name.owner().into(),
            name: name.name().into(),
        }),
        parameters: json!({
            "recipe": "desktop_release",
            "commit": wanted.commit.as_str(),
            "target": wanted.target.as_str(),
            "version": wanted.version.to_string(),
            "trigger": "operator",
            "origin": "default_branch",
        }),
        secrets: Vec::new(),
        limits: Limits {
            seconds: 7200,
            idle_seconds: 300,
            memory_bytes: 8 * GIB,
            disk_bytes: 40 * GIB,
            orphan_seconds: 90,
        },
        machine: wanted.machine,
    })
}
