//! How a failure of a workstream appears in a GraphQL response (K7). Each message is a fixed
//! sentence: no value of the input, so never a text of the person (LOG-007).

use async_graphql::Error as GraphQlError;

use crate::{
    api_errors::{ErrorCode, FieldError, coded, internal, invalid},
    work::workstreams::Error,
};

pub(super) fn bad_id(field: &'static str) -> GraphQlError {
    invalid(&[FieldError::new(field, "Not a valid ID.")])
}

/// The GraphQL error with its `extensions.code`; a fault of the hub shows no detail.
pub(in crate::work::workstreams) fn to_graphql(error: Error) -> GraphQlError {
    let missing = |words: &str| coded(words, ErrorCode::NotFound);
    let conflict = |words: &str| coded(words, ErrorCode::Conflict);
    match error {
        Error::NotFound => missing("No workstream has this ID."),
        Error::NoPiece => missing("No piece has this ID."),
        Error::NoDecision => missing("No decision has this ID."),
        Error::NoProject => missing("No project has one of these IDs."),
        Error::NoRepository => missing("No repository has this ID."),
        Error::NoBot => missing("No bot has this ID."),
        Error::NoThread => missing("No thread has this ID."),
        Error::Invalid(fields) => invalid(&fields),
        Error::Stale => conflict("It changed since you read it. Read it again."),
        Error::RequestTaken => conflict("This request made a piece of a different workstream."),
        Error::ThreadWorks => conflict("A thread of the workstream works: stop it first."),
        Error::PullRequestTaken => conflict("The pull request belongs to a different piece."),
        Error::Unreadable
        | Error::Lead(_)
        | Error::Audit(_)
        | Error::Encoding(_)
        | Error::Database(_) => internal(error),
    }
}
