//! K-E1 Section 13.7.

use async_graphql::{Error as GraphQlError, Value};

use crate::{engine::sources::LiveFailure, work::projects::forge::failure};

fn code(error: &GraphQlError) -> Option<&Value> {
    error.extensions.as_ref()?.get("code")
}

fn said(error: &GraphQlError) -> (&str, String) {
    let code = match code(error) {
        Some(Value::String(code)) => code.clone(),
        other => panic!("no code: {other:?}"),
    };
    (error.message.as_str(), code)
}

#[test]
fn od_e14_a_change_that_could_not_connect_says_nothing_was_changed() {
    let error = failure::unsent(LiveFailure::Unreachable);
    assert_eq!(
        said(&error),
        (
            "GitHub could not be reached. Nothing was changed.",
            "UNAVAILABLE".to_owned()
        )
    );
    assert_eq!(said(&failure::unsent(LiveFailure::Paused)).1, "CONFLICT");
}
