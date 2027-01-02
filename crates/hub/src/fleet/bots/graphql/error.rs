//! How a failure of a bot appears in a GraphQL response (K7; Section 6.15.1 of
//! agent-threads.md, "Validation and errors"). Each message is a fixed sentence: no value of the
//! input, so never the instructions (THR-280).

use async_graphql::Error as GraphQlError;

use crate::{
    api_errors::{ErrorCode, FieldError, coded, internal, invalid},
    fleet::bots::{Error, definition::Refusal},
};

pub(super) fn refused(refusals: &[Refusal]) -> GraphQlError {
    let fields: Vec<FieldError> = (refusals.iter())
        .map(|refusal| FieldError::new(refusal.field, refusal.message))
        .collect();
    invalid(&fields)
}

pub(super) fn bad_id(field: &'static str) -> GraphQlError {
    invalid(&[FieldError::new(field, "Not a valid ID.")])
}

/// The GraphQL error with its `extensions.code`; a fault of the hub shows no detail.
pub(super) fn to_graphql(error: Error) -> GraphQlError {
    match error {
        Error::NotFound => coded("No bot has this ID.", ErrorCode::NotFound),
        Error::NoProject => coded("No project has this ID.", ErrorCode::NotFound),
        Error::NoRepository => coded("No repository has this ID.", ErrorCode::NotFound),
        Error::NoDevice => coded("No device has this ID.", ErrorCode::NotFound),
        Error::Invalid(refusals) => refused(&refusals),
        Error::NameTaken => coded("A different bot has this name.", ErrorCode::Conflict),
        Error::Stale => coded(
            "The bot changed since you read it. Read it again.",
            ErrorCode::Conflict,
        ),
        Error::RunActive => coded(
            "A run of the bot is active: stop it first.",
            ErrorCode::Conflict,
        ),
        Error::RunnerBusy => coded(
            "The runner of the hub cannot take the stop now. Try again.",
            ErrorCode::Unavailable,
        ),
        Error::NodeRun => coded(
            "This run is on a node: stop it from its thread.",
            ErrorCode::Conflict,
        ),
        Error::RequestTaken => coded(
            "This request started a run of a different bot.",
            ErrorCode::Conflict,
        ),
        Error::NoAccount => coded("No account has this ID.", ErrorCode::NotFound),
        Error::NoRunner => coded(
            "The runner of the hub is not ready, or each of its slots is busy. Try again.",
            ErrorCode::Unavailable,
        ),
        Error::Installing => coded(
            "The hub installs this program first. Try again in a few minutes.",
            ErrorCode::Unavailable,
        ),
        Error::Checking => coded(
            "A test of this account runs, or the last one started less than a minute ago.",
            ErrorCode::Conflict,
        ),
        Error::NoHubSignIn => coded(
            "The hub holds no copy of the sign-in of this program.",
            ErrorCode::NotFound,
        ),
        Error::Switch(switch) => switch.into_graphql(),
        Error::Unreadable
        | Error::Devices(_)
        | Error::Audit(_)
        | Error::Database(_)
        | Error::Sealing(_)
        | Error::Notice(_) => internal(error),
    }
}
