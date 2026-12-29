//! The real `access` fields keep their own guard (API-003).

use async_graphql::{EmptySubscription, Schema};

use super::{assert_unauthenticated, clock, now, operator};
use crate::fleet::access::graphql;

#[tokio::test]
async fn api_003_access_fields_refuse_without_an_identity_even_without_the_backstop() {
    let schema = Schema::build(graphql::Query, graphql::Mutation, EmptySubscription)
        .data(clock(now()))
        .data(operator())
        .finish();
    assert_unauthenticated(&schema.execute("{ me { id } }").await);
    assert_unauthenticated(&schema.execute("mutation { logout }").await);
}
