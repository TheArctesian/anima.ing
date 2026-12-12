//! K1 documents used by operator container follow.

use graphql_client::GraphQLQuery;

use crate::hub::scalars::DateTime;

#[derive(GraphQLQuery)]
#[graphql(
    schema_path = "schema.graphql",
    query_path = "src/containers/follow/start.graphql"
)]
pub struct StartContainerFollow;

#[derive(GraphQLQuery)]
#[graphql(
    schema_path = "schema.graphql",
    query_path = "src/containers/follow/status.graphql"
)]
pub struct ContainerFollowStatus;

#[derive(GraphQLQuery)]
#[graphql(
    schema_path = "schema.graphql",
    query_path = "src/containers/follow/page.graphql"
)]
pub struct ContainerFollowPage;

#[derive(GraphQLQuery)]
#[graphql(
    schema_path = "schema.graphql",
    query_path = "src/containers/follow/stop.graphql"
)]
pub struct StopContainerFollow;
