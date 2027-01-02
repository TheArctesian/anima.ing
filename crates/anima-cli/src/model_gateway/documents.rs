//! The variables of `GatewayConnect` hold the key of a provider, so they derive no `Debug`
//! (CMD-014, LOG-007).

use graphql_client::GraphQLQuery;

use crate::hub::scalars::DateTime;

#[derive(GraphQLQuery)]
#[graphql(
    schema_path = "schema.graphql",
    query_path = "src/model_gateway/documents.graphql",
    response_derives = "Debug, Serialize, Clone"
)]
pub struct GatewayUpstreams;

#[derive(GraphQLQuery)]
#[graphql(
    schema_path = "schema.graphql",
    query_path = "src/model_gateway/documents.graphql",
    response_derives = "Debug, Serialize, Clone"
)]
pub struct GatewayCatalogue;

#[derive(GraphQLQuery)]
#[graphql(
    schema_path = "schema.graphql",
    query_path = "src/model_gateway/documents.graphql",
    response_derives = "Debug, Serialize, Clone"
)]
pub struct GatewayConnect;

#[derive(GraphQLQuery)]
#[graphql(
    schema_path = "schema.graphql",
    query_path = "src/model_gateway/documents.graphql",
    response_derives = "Debug, Serialize, Clone"
)]
pub struct GatewayOffer;

#[derive(GraphQLQuery)]
#[graphql(
    schema_path = "schema.graphql",
    query_path = "src/model_gateway/documents.graphql",
    response_derives = "Debug, Serialize, Clone"
)]
pub struct GatewayDisconnect;
