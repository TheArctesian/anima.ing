use graphql_client::GraphQLQuery;

use crate::hub::scalars::DateTime;

#[derive(GraphQLQuery)]
#[graphql(
    schema_path = "schema.graphql",
    query_path = "src/hosting/capabilities.graphql",
    response_derives = "Debug, Serialize"
)]
pub struct HostingCapabilities;

#[derive(GraphQLQuery)]
#[graphql(
    schema_path = "schema.graphql",
    query_path = "src/hosting/revision.graphql",
    response_derives = "Debug, Serialize"
)]
pub struct HostingCatalogueRevision;

#[derive(GraphQLQuery)]
#[graphql(
    schema_path = "schema.graphql",
    query_path = "src/hosting/prepare.graphql",
    response_derives = "Debug, Serialize"
)]
pub struct HostingPrepare;

#[derive(GraphQLQuery)]
#[graphql(
    schema_path = "schema.graphql",
    query_path = "src/hosting/status.graphql",
    response_derives = "Debug, Serialize, Clone"
)]
pub struct HostingStatus;

#[derive(GraphQLQuery)]
#[graphql(
    schema_path = "schema.graphql",
    query_path = "src/hosting/apply.graphql"
)]
pub struct HostingInstallApply;
