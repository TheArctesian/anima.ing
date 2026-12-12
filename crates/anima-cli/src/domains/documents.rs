use graphql_client::GraphQLQuery;

use crate::hub::scalars::DateTime;

#[derive(GraphQLQuery)]
#[graphql(
    schema_path = "schema.graphql",
    query_path = "src/domains/documents.graphql",
    response_derives = "Debug, Serialize"
)]
pub struct DomainConnect;

#[derive(GraphQLQuery)]
#[graphql(
    schema_path = "schema.graphql",
    query_path = "src/domains/documents.graphql",
    response_derives = "Debug, Serialize"
)]
pub struct DomainZones;

#[derive(GraphQLQuery)]
#[graphql(
    schema_path = "schema.graphql",
    query_path = "src/domains/documents.graphql",
    response_derives = "Debug, Serialize"
)]
pub struct DomainStatus;
