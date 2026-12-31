//! Runs only under `cargo test --release -p anima-hub schema`, which the gates do not run.

use async_graphql::{EmptySubscription, Schema, value};

use super::{Mutation, Query, harden, production_build};

/// The real root types under `harden`, as `build_schema` applies it, without the access
/// backstop: these tests are about the limits, not about sign-in (that is `access`'s and the
/// `it` crate's).
fn hardened() -> Schema<Query, Mutation, EmptySubscription> {
    harden(
        Schema::build(Query::default(), Mutation::default(), EmptySubscription),
        production_build(),
    )
    .finish()
}

const INTROSPECTION: &str = "{ __schema { queryType { name } } }";

#[tokio::test]
async fn api_007_release_build_answers_introspection_with_null() {
    let response = hardened().execute(INTROSPECTION).await;
    assert_eq!(response.data, value!({ "__schema": null }));
}
