//! A2r: save one intent before sending it. Recovery has no mutation path.
use super::{record, source_build_queue};
use crate::auth::documents::{Me, me};
use crate::private_file;
use crate::{failure::Failure, hub::Hub, invocation::Invocation};
use graphql_client::GraphQLQuery;
use serde::{Deserialize, Serialize};
use std::path::Path;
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
struct Saved {
    version: u8,
    origin: String,
    operator: String,
    input: SourceBuildInput,
}

fn uncertain() -> Failure {
    Failure::Conflict {
        message: concat!(
            "Source build outcome is uncertain. Check the original Hub, operator and saved request. ",
            "Recovery never queues a build."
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
) -> Result<(), Failure> {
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
    store(path, &contents)
}

fn store(path: &Path, contents: &[u8]) -> Result<(), Failure> {
    let folder = path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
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
    let meta = path.symlink_metadata().map_err(|_| uncertain())?;
    if !meta.is_file() || meta.len() > 4096 {
        return Err(uncertain());
    }
    let bytes = private_file::read(path)
        .map_err(|_| uncertain())?
        .ok_or_else(uncertain)?;
    if bytes.len() > 4096 {
        return Err(uncertain());
    }
    let saved: Saved = serde_json::from_slice(&bytes).map_err(|_| uncertain())?;
    validate(&saved.input)?;
    Ok(saved)
}

pub(super) async fn lookup(invocation: &Invocation, path: &Path) -> Result<(), Failure> {
    let intent = load(path)?;
    let hub = invocation.hub()?;
    if intent.version != 1 || intent.origin != hub.origin().as_text() {
        return Err(uncertain());
    }
    // Use this same authenticated client for both reads. Never send saved source inputs
    // to an operator who has switched accounts on the same Hub.
    if hub.run::<Me>(me::Variables).await?.me.id != intent.operator {
        return Err(uncertain());
    }
    let answer = hub
        .run::<SourceBuildRecovery>(Variables {
            input: intent.input,
        })
        .await?;
    if answer.me.id != intent.operator {
        return Err(uncertain());
    }
    let status = answer.source_build_recovery.ok_or_else(uncertain)?;
    invocation.output.data(&status, |build| {
        record(&build.id, &build.state, build.attempt, None)
    })
}
