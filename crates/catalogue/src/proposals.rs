//! Proposals of newer pinned versions (HOST-067, task H318): for each entry, a newer stable tag
//! of its main image in the same scheme and major version, with the digest and the processor
//! types of each image that moves with it. A hold list keeps an entry at its version.
//! The caller reads the registries through [`Registry`]; nothing here runs code of a recipe,
//! starts a container or pulls an image, and nothing merges or updates an application by itself
//! (R-918 item 6, HOST-021, ETH-004).

mod built;
mod change;
mod choice;
mod command;
mod holds;
mod locate;
mod tag;

#[cfg(test)]
mod tests;

pub use change::{ChangeError, Changed, change, stale};
pub use choice::{Options, Outcome, Skip, propose};
pub use command::{CommandError, Report, Request, Written, list, write};
pub use holds::{Hold, HoldsError, holds};

use chrono::{DateTime, Utc};
use serde::Serialize;

/// What a registry gives for one tag, with no pull: the digest of its index or manifest and the
/// processor types of that digest.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Manifest {
    /// `sha256:` and 64 hexadecimal digits.
    pub digest: String,
    /// `os/architecture` or `os/architecture/variant`, in the order of the registry.
    pub platforms: Vec<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum NotRead {
    #[error("the image is at a registry that the tool does not read")]
    Registry,
    #[error("the registry has no such tag")]
    Missing,
    #[error("the registry was not read")]
    Failed,
}

/// The registries, read with no account and no pull. A repository is the text of an image of an
/// entry before `@`, for example `ghcr.io/immich-app/immich-server` or `ollama/ollama`.
pub trait Registry {
    /// Each tag of `repository`.
    ///
    /// # Errors
    /// [`NotRead`] when the registry is not one the tool reads or was not read.
    fn tags(&mut self, repository: &str) -> Result<Vec<String>, NotRead>;

    /// The digest and the processor types of `tag`.
    ///
    /// # Errors
    /// [`NotRead::Missing`] when the tag is not there; a different [`NotRead`] otherwise.
    fn manifest(&mut self, repository: &str, tag: &str) -> Result<Manifest, NotRead>;

    /// The time at which the image of `reference`, a tag or a digest, was built, from its
    /// configuration (for an index, the configuration of its first Linux image); none when the
    /// image does not say.
    ///
    /// # Errors
    /// [`NotRead::Missing`] when the reference is not there; a different [`NotRead`] otherwise.
    fn built(
        &mut self,
        repository: &str,
        reference: &str,
    ) -> Result<Option<DateTime<Utc>>, NotRead>;
}

/// One image of an entry that moves with its version.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Moved {
    /// The place of the image in `anima.images`.
    #[serde(skip)]
    pub index: usize,
    pub service: String,
    /// The tag that the entry pins now.
    pub from: String,
    pub tag: String,
    /// `repository@sha256:<64 hex digits>`.
    pub image: String,
    pub platforms: Vec<String>,
}

/// A newer version of one entry, with each image that moves with it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Proposal {
    pub entry: String,
    pub from: String,
    pub to: String,
    /// The version leaves the major version of the entry (`--major`).
    pub major: bool,
    pub images: Vec<Moved>,
}
