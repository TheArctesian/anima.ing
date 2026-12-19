//! The model-address operations shared with K1, checked at build time (CMD-004).

use graphql_client::GraphQLQuery;

#[derive(GraphQLQuery)]
#[graphql(
    schema_path = "schema.graphql",
    query_path = "src/model_address/catalog.graphql",
    response_derives = "Serialize"
)]
pub struct ModelAddressModels;

#[derive(GraphQLQuery)]
#[graphql(
    schema_path = "schema.graphql",
    query_path = "src/model_address/credential.graphql"
)]
pub struct IssueModelAddressCredential;

#[derive(GraphQLQuery)]
#[graphql(
    schema_path = "schema.graphql",
    query_path = "src/model_address/credential.graphql"
)]
pub struct RevokeModelAddressCredential;

#[derive(GraphQLQuery)]
#[graphql(
    schema_path = "schema.graphql",
    query_path = "src/model_address/credential.graphql"
)]
pub struct FirstModelAddressCredential;
