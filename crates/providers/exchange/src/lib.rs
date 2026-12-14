//! What a source provider and the engine say to each other (SRC-001, SRC-006, REPO-E-002).
//!
//! A provider crate depends on this crate only, so it cannot reach the network, the database or
//! a secret. A write is a named [`Change`] of checked parts (OD-E14).

mod change;
mod declaration;
mod exchange;
mod parts;
mod registration;
mod target;

pub use change::{
    Change, ChangePath, ChangeReply, Changes, Fixed, Limit, Receipt, Refusal, Rendered, Settled,
    Verb,
};
pub use declaration::{
    AccountKey, Acquisition, AppKey, Declaration, MIN_POLL_INTERVAL_SECONDS, Minted, Minting,
};
pub use exchange::{
    Body, Method, Normalised, Problem, Request, RequestError, Response, VOLATILE, stored_slice,
};
pub use parts::{
    BranchName, CloseReason, CommitSha, InputName, InputValue, Inputs, IssueState, Label, Labels,
    MergeMethod, Number, PartError, RepositoryName, RunId, StatusContext, StatusDescription,
    StatusState, TargetUrl, Text, Title, WorkflowId,
};
pub use registration::{Converted, Installation, ManifestFacts, Owner, Registration, Webhook};
pub use target::Target;

#[cfg(test)]
mod tests;
