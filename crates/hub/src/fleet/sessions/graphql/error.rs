//! K7, API-010.

use async_graphql::{Error as GraphQlError, ErrorExtensions};

use crate::{
    api_errors::{ErrorCode, coded, internal, invalid},
    fleet::sessions::{Conflict, Error},
};

const UNAVAILABLE_MESSAGE: &str = "The hub cannot start a session now. Try again in a moment.";

/// The GraphQL error with its `extensions.code` (K7); a dependency failure shows no detail.
pub(in crate::fleet::sessions) fn to_graphql(error: Error) -> GraphQlError {
    match error {
        Error::NotFound(missing) => coded(format!("No such {missing}."), ErrorCode::NotFound),
        Error::Validation(fields) => invalid(&fields),
        Error::Conflict(conflict) => refused(conflict),
        Error::Unavailable => coded(UNAVAILABLE_MESSAGE.to_owned(), ErrorCode::Unavailable),
        Error::Devices(_)
        | Error::Events(_)
        | Error::Credentials(_)
        | Error::Trust(_)
        | Error::Random(_)
        | Error::Database(_)
        | Error::Context(_) => internal(error),
    }
}

/// A `CONFLICT`. The session limit also gives `extensions.reason` `SESSION_LIMIT`: a client may try that start again
/// after a drop, and no other conflict (K4 Section 1, RA-054, R-911).
fn refused(conflict: Conflict) -> GraphQlError {
    let error = coded(conflict.to_string(), ErrorCode::Conflict);
    if conflict == Conflict::SessionLimit {
        return error.extend_with(|_, extensions| extensions.set("reason", "SESSION_LIMIT"));
    }
    error
}
