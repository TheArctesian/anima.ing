use async_graphql::Value;

use super::*;
use crate::fleet::devices::graphql::error::to_graphql;

fn code_of(error: &async_graphql::Error) -> Value {
    error
        .extensions
        .as_ref()
        .and_then(|extensions| extensions.get("code"))
        .cloned()
        .expect("every devices error has a code")
}

#[test]
fn k7_not_found_has_code_not_found_and_names_what_is_missing() {
    let error = to_graphql(Error::NotFound(Missing::Site(home())));
    assert_eq!(code_of(&error), Value::from("NOT_FOUND"));
    assert!(error.message.contains(HOME));
}

#[test]
fn k7_database_failure_is_internal_with_a_generic_message() {
    let error = to_graphql(Error::Database(sqlx::Error::Protocol(
        "SELECT secret FROM devices.devices".into(),
    )));
    assert_eq!(code_of(&error), Value::from("INTERNAL"));
    assert!(error.source.is_some(), "the cause is kept for a log layer");
    assert!(!error.message.contains("SELECT") && !error.message.contains("devices."));
}
