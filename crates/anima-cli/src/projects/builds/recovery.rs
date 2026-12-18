//! A2r: save one intent before sending it. Recovery has no mutation path.
use super::{record, source_build_queue};
use crate::auth::documents::{Me, me};
use crate::private_file;
use crate::{failure::Failure, hub::Hub, invocation::Invocation};
use graphql_client::GraphQLQuery;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use uuid::Uuid;

#[derive(GraphQLQuery)]
#[graphql(
    schema_path = "schema.graphql",
    query_path = "src/projects/builds/recovery.graphql",
    response_derives = "Serialize",
    variables_derives = "Deserialize, Clone",
    skip_serializing_none
)]
struct SourceBuildRecovery;

use source_build_recovery::{SourceBuildInput, Variables};

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Saved {
    version: u8,
    origin: String,
    operator: String,
    input: SourceBuildInput,
}

pub(super) fn uncertain() -> Failure {
    Failure::Conflict {
        message: concat!(
            "Source build outcome is uncertain. Check the original Hub, operator and saved request. ",
            "Use anima project build recover FILE with the saved request. Do not submit again."
        )
        .into(),
    }
}

fn cannot_save() -> Failure {
    Failure::Conflict {
        message: "Could not save a new private request file. No build was submitted.".into(),
    }
}

pub(super) async fn save(
    hub: &Hub,
    path: &Path,
    input: &mut source_build_queue::SourceBuildInput,
) -> Result<Saved, Failure> {
    input.request = Some(Uuid::new_v4().to_string());
    let value = serde_json::to_value(input).map_err(|_| cannot_save())?;
    let input: SourceBuildInput = serde_json::from_value(value).map_err(|_| cannot_save())?;
    validate(&input).map_err(|_| cannot_save())?;
    let answer = hub
        .run::<SourceBuildRecovery>(Variables {
            input: input.clone(),
        })
        .await
        .map_err(|_| Failure::Conflict {
            message:
                "Source recovery is unavailable for this Hub or sign-in. No build was submitted."
                    .into(),
        })?;
    if answer.source_build_recovery.is_some() || answer.me.id.is_empty() {
        return Err(cannot_save());
    }
    let intent = Saved {
        version: 1,
        origin: hub.origin().as_text(),
        operator: answer.me.id,
        input,
    };
    let contents = serde_json::to_vec(&intent).map_err(|_| cannot_save())?;
    store(path, &contents)?;
    Ok(intent)
}

// Windows private directory checks require an absolute path. Do not canonicalize
// the final component: saving must never replace a file and reading must refuse links.
fn intent_path(path: &Path) -> Option<PathBuf> {
    path.file_name()?;
    #[cfg(windows)]
    {
        use std::path::{Component, Prefix};
        let local = path.components().all(|part| match part {
            Component::Prefix(prefix) => {
                path.is_absolute()
                    && matches!(prefix.kind(), Prefix::Disk(_) | Prefix::VerbatimDisk(_))
            }
            Component::RootDir => path.is_absolute(),
            Component::ParentDir => false,
            Component::CurDir => true,
            Component::Normal(name) => {
                let bytes = name.as_encoded_bytes();
                !bytes.contains(&b':') && !matches!(bytes.last(), Some(b'.' | b' '))
            }
        });
        if !local {
            return None;
        }
    }
    std::path::absolute(path).ok()
}

fn store(path: &Path, contents: &[u8]) -> Result<(), Failure> {
    let path = intent_path(path).ok_or_else(cannot_save)?;
    let folder = path.parent().ok_or_else(cannot_save)?;
    let name = path
        .file_name()
        .and_then(|name| name.to_str())
        .ok_or_else(cannot_save)?;
    if contents.len() > 4096 {
        return Err(cannot_save());
    }
    private_file::write_new(folder, name, contents).map_err(|_| cannot_save())
}

fn validate(input: &SourceBuildInput) -> Result<(), Failure> {
    for id in [
        input.request.as_deref().ok_or_else(uncertain)?,
        &input.repository,
    ] {
        if !Uuid::parse_str(id).is_ok_and(|uuid| !uuid.is_nil() && uuid.to_string() == id) {
            return Err(uncertain());
        }
    }
    if input.commit.len() != 40
        || input.commit.bytes().all(|b| b == b'0')
        || !input.commit.bytes().all(|b| b.is_ascii_hexdigit())
    {
        return Err(uncertain());
    }
    Ok(())
}

fn load(path: &Path) -> Result<Saved, Failure> {
    let path = intent_path(path).ok_or_else(uncertain)?;
    let meta = path.symlink_metadata().map_err(|_| uncertain())?;
    if !meta.is_file() || meta.len() > 4096 {
        return Err(uncertain());
    }
    let bytes = private_file::read(&path)
        .map_err(|_| uncertain())?
        .ok_or_else(uncertain)?;
    if bytes.len() > 4096 {
        return Err(uncertain());
    }
    let saved: Saved = serde_json::from_slice(&bytes).map_err(|_| uncertain())?;
    validate(&saved.input)?;
    Ok(saved)
}

pub(super) async fn lookup(
    invocation: &Invocation,
    path: &Path,
    checks: u16,
) -> Result<(), Failure> {
    follow(invocation, load(path)?, checks, None).await
}

pub(super) async fn follow(
    invocation: &Invocation,
    intent: Saved,
    checks: u16,
    acknowledged: Option<String>,
) -> Result<(), Failure> {
    let hub = invocation.hub()?;
    if hub.declares_agent() || intent.version != 1 || intent.origin != hub.origin().as_text() {
        return Err(uncertain());
    }
    let binding = std::sync::OnceLock::new();
    if let Some(job) = acknowledged {
        binding.set(job).map_err(|_| uncertain())?;
    }
    let follow = crate::hosting::watch_receipts(
        || async {
            // Authenticate before each disclosure of the saved source inputs.
            if hub.run::<Me>(me::Variables).await?.me.id != intent.operator {
                return Err(uncertain());
            }
            let answer = hub
                .run::<SourceBuildRecovery>(Variables {
                    input: intent.input.clone(),
                })
                .await?;
            let status = answer.source_build_recovery.ok_or_else(uncertain)?;
            if answer.me.id != intent.operator
                || status.attempt < 0
                || !Uuid::parse_str(&status.id)
                    .is_ok_and(|v| !v.is_nil() && v.to_string() == status.id)
                || !matches!(
                    status.state.as_str(),
                    "queued"
                        | "claimed"
                        | "preparing"
                        | "running"
                        | "finishing"
                        | "done"
                        | "failed"
                        | "stopped"
                )
                || binding.get_or_init(|| status.id.clone()) != &status.id
            {
                return Err(uncertain());
            }
            Ok(status)
        },
        |row| {
            !matches!(
                row.state.as_str(),
                "queued" | "claimed" | "preparing" | "running" | "finishing"
            )
        },
        checks,
        None,
    );
    // An unresolved later read must not return a stale, successful observation.
    let status = if checks == 1 {
        follow.await?
    } else {
        tokio::time::timeout(std::time::Duration::from_secs(25), follow)
            .await
            .map_err(|_| uncertain())??
    }
    .request;
    invocation.output.data(&status, |build| {
        record(&build.id, &build.state, build.attempt, None)
    })
}

#[test]
fn a2r_relative_request_uses_an_absolute_private_directory() {
    for path in ["request.json", "./requests/pending.json"] {
        let file = intent_path(Path::new(path)).unwrap();
        assert!(file.is_absolute());
        assert_eq!(file, std::env::current_dir().unwrap().join(path));
    }
}

#[cfg(all(test, windows))]
#[test]
fn a2r_rejects_ambiguous_windows_request_paths() {
    for path in [
        r"C:file",
        r"\file",
        r"sub\..\file",
        r"sub\C:file",
        r"file:stream",
        r"sub\.. \file",
        r"\\.\NUL",
    ] {
        assert!(intent_path(Path::new(path)).is_none(), "{path}");
    }
}

pub(super) async fn retained(invocation: &Invocation, path: &Path) -> Result<(), Failure> {
    use crate::output::Table;
    let unavailable = || Failure::Conflict {
        message: "Retained storage evidence is unavailable. No build was submitted.".into(),
    };
    let intent = load(path).map_err(|_| unavailable())?;
    let hub = invocation.hub()?;
    if hub.declares_agent()
        || intent.version != 1
        || intent.origin != hub.origin().as_text()
        || hub
            .run::<Me>(me::Variables)
            .await
            .map_err(|_| unavailable())?
            .me
            .id
            != intent.operator
    {
        return Err(unavailable());
    }
    let answer = hub
        .run::<SourceBuildRecovery>(Variables {
            input: intent.input.clone(),
        })
        .await
        .map_err(|_| unavailable())?;
    if answer.me.id != intent.operator {
        return Err(unavailable());
    }
    let job = answer
        .source_build_recovery
        .filter(|j| j.state == "done" && j.attempt > 0)
        .ok_or_else(unavailable)?;
    let id = Uuid::parse_str(&job.id)
        .ok()
        .filter(|v| !v.is_nil())
        .ok_or_else(unavailable)?;
    let attempt = u32::try_from(job.attempt).map_err(|_| unavailable())?;
    let body = serde_json::json!({"job":id,"attempt":attempt,"input":intent.input});
    let target = match body["input"]["target"].as_str() {
        Some("LINUX_X86_64") => "linux/amd64",
        Some("LINUX_AARCH64") => "linux/arm64",
        _ => return Err(unavailable()),
    };
    let result = hub
        .retained_summary(&body, target)
        .await
        .ok_or_else(unavailable)?;
    invocation.output.data(&result, |output| {
        let mut table = Table::record();
        table.pair("Storage", "Verified retained archive");
        table.pair("Source", "Unproven");
        table.pair("Target", output.target.as_str());
        table.pair("Archive bytes", output.archive_bytes.as_str());
        table.pair("Selected digest", output.selected_digest.as_str());
        table
    })
}
