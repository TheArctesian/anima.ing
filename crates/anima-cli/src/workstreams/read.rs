//! `anima code stream list` and `get`, and the lookup of a workstream by its ID or name.

use super::documents::{WorkstreamGet, WorkstreamList, workstream_get, workstream_list};
use super::render;
use crate::failure::{Failure, Hint};
use crate::hub::Hub;
use crate::invocation::Invocation;

/// One workstream as `workstreams` lists it.
pub type Listed = workstream_list::WorkstreamListWorkstreams;
/// One workstream with its brief, pieces and decisions.
pub type Full = workstream_get::WorkstreamGetWorkstream;

pub(super) fn missing(message: String) -> Failure {
    Failure::NotFound {
        message,
        hint: Some(Hint::run("anima code stream list")),
    }
}

/// Each workstream, the ones that wait for the person first.
///
/// # Errors
/// The hub's refusal.
pub async fn all(hub: &Hub) -> Result<Vec<Listed>, Failure> {
    let answer = hub.run::<WorkstreamList>(workstream_list::Variables);
    Ok(answer.await?.workstreams)
}

/// The workstream with this ID or exact name. Two may have one name: then only the ID finds one.
///
/// # Errors
/// [`Failure::NotFound`] when no workstream or more than one has it; the hub's refusal.
pub async fn find(hub: &Hub, stream: &str) -> Result<Listed, Failure> {
    let streams = all(hub).await?;
    if let Some(found) = streams.iter().find(|candidate| candidate.id == stream) {
        return Ok(found.clone());
    }
    let mut named = (streams.into_iter()).filter(|candidate| candidate.name == stream);
    match (named.next(), named.next()) {
        (Some(found), None) => Ok(found),
        (None, _) => Err(missing(format!(
            "No workstream has the ID or name {stream}."
        ))),
        (Some(_), Some(_)) => Err(missing(format!(
            "More than one workstream has the name {stream}: give the ID."
        ))),
    }
}

/// The whole workstream with this ID or exact name.
///
/// # Errors
/// As [`find`].
pub async fn full(hub: &Hub, stream: &str) -> Result<Full, Failure> {
    let id = find(hub, stream).await?.id;
    let answer = hub.run::<WorkstreamGet>(workstream_get::Variables { id });
    let found = answer.await?.workstream;
    found.ok_or_else(|| missing(format!("The workstream {stream} was deleted.")))
}

#[derive(Debug, clap::Args)]
pub struct ListArgs;

impl ListArgs {
    /// Prints the workstreams as a table or, with `--json`, as the K1 values.
    ///
    /// # Errors
    /// The hub's refusal.
    pub async fn run(self, invocation: &Invocation) -> Result<(), Failure> {
        let streams = all(&invocation.hub()?).await?;
        (invocation.output).data(&streams, |streams| render::streams(streams))
    }
}

#[derive(Debug, clap::Args)]
pub struct GetArgs {
    /// The workstream's ID or name.
    stream: String,
}

impl GetArgs {
    /// Prints the whole workstream.
    ///
    /// # Errors
    /// [`Failure::NotFound`] for an unknown workstream; the hub's refusal.
    pub async fn run(self, invocation: &Invocation) -> Result<(), Failure> {
        let stream = full(&invocation.hub()?, &self.stream).await?;
        invocation.output.data(&stream, render::stream)
    }
}
