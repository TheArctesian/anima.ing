use graphql_client::GraphQLQuery;

use crate::hub::scalars::DateTime;

#[derive(GraphQLQuery)]
#[graphql(
    schema_path = "schema.graphql",
    query_path = "src/problems/device.graphql",
    response_derives = "Debug",
    variables_derives = "Debug"
)]
pub struct BriefDevice;

#[derive(GraphQLQuery)]
#[graphql(
    schema_path = "schema.graphql",
    query_path = "src/problems/peers.graphql",
    response_derives = "Debug",
    variables_derives = "Debug"
)]
pub struct BriefPeers;
