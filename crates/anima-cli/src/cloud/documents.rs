//! The variables of `CloudConnect` hold the credentials of a person's cloud account, so they
//! derive no `Debug` (CMD-014, LOG-007).

use graphql_client::GraphQLQuery;

use crate::hub::scalars::DateTime;

#[derive(GraphQLQuery)]
#[graphql(
    schema_path = "schema.graphql",
    query_path = "src/cloud/account/providers.graphql",
    response_derives = "Debug, Serialize, Clone"
)]
pub struct CloudProviders;

#[derive(GraphQLQuery)]
#[graphql(
    schema_path = "schema.graphql",
    query_path = "src/cloud/account/list.graphql",
    response_derives = "Debug, Serialize, Clone"
)]
pub struct CloudAccounts;

#[derive(GraphQLQuery)]
#[graphql(
    schema_path = "schema.graphql",
    query_path = "src/cloud/account/options.graphql",
    response_derives = "Debug, Serialize, Clone, PartialEq",
    variables_derives = "Debug"
)]
pub struct CloudAccountOptions;

#[derive(GraphQLQuery)]
#[graphql(
    schema_path = "schema.graphql",
    query_path = "src/cloud/account/connect.graphql",
    response_derives = "Debug, Serialize",
    skip_serializing_none
)]
pub struct CloudConnect;

#[derive(GraphQLQuery)]
#[graphql(
    schema_path = "schema.graphql",
    query_path = "src/cloud/account/disconnect.graphql",
    response_derives = "Debug, Serialize",
    variables_derives = "Debug"
)]
pub struct CloudDisconnect;

#[derive(GraphQLQuery)]
#[graphql(
    schema_path = "schema.graphql",
    query_path = "src/cloud/server/list.graphql",
    response_derives = "Debug, Serialize, Clone, PartialEq"
)]
pub struct CloudServers;

#[derive(GraphQLQuery)]
#[graphql(
    schema_path = "schema.graphql",
    query_path = "src/cloud/server/create.graphql",
    response_derives = "Debug, Serialize",
    variables_derives = "Debug, Deserialize"
)]
pub struct CloudServerCreate;

#[derive(GraphQLQuery)]
#[graphql(
    schema_path = "schema.graphql",
    query_path = "src/cloud/server/delete.graphql",
    response_derives = "Debug, Serialize",
    variables_derives = "Debug"
)]
pub struct CloudServerDelete;

#[derive(GraphQLQuery)]
#[graphql(
    schema_path = "schema.graphql",
    query_path = "src/cloud/account/limit.graphql",
    response_derives = "Debug, Serialize",
    variables_derives = "Debug"
)]
pub struct CloudAccountLimit;

#[derive(GraphQLQuery)]
#[graphql(
    schema_path = "schema.graphql",
    query_path = "src/cloud/server/end.graphql",
    response_derives = "Debug, Serialize",
    variables_derives = "Debug"
)]
pub struct CloudServerEnd;

#[derive(GraphQLQuery)]
#[graphql(
    schema_path = "schema.graphql",
    query_path = "src/cloud/account/found.graphql",
    response_derives = "Debug, Serialize, Clone",
    variables_derives = "Debug"
)]
pub struct CloudFoundServers;

#[derive(GraphQLQuery)]
#[graphql(
    schema_path = "schema.graphql",
    query_path = "src/cloud/server/forget.graphql",
    response_derives = "Debug, Serialize",
    variables_derives = "Debug"
)]
pub struct CloudServerForget;

/// Its answer holds an install code, so it derives no `Debug` (LOG-007).
#[derive(GraphQLQuery)]
#[graphql(
    schema_path = "schema.graphql",
    query_path = "src/cloud/server/import.graphql",
    response_derives = "Serialize",
    variables_derives = "Debug"
)]
pub struct CloudServerImport;

#[derive(GraphQLQuery)]
#[graphql(
    schema_path = "schema.graphql",
    query_path = "src/cloud/server/several.graphql",
    response_derives = "Debug, Serialize",
    variables_derives = "Debug"
)]
pub struct CloudServersPlan;

#[derive(GraphQLQuery)]
#[graphql(
    schema_path = "schema.graphql",
    query_path = "src/cloud/server/several.graphql",
    response_derives = "Debug, Serialize",
    variables_derives = "Debug"
)]
pub struct CloudServersCreate;

#[derive(GraphQLQuery)]
#[graphql(
    schema_path = "schema.graphql",
    query_path = "src/cloud/server/several.graphql",
    response_derives = "Debug, Serialize",
    variables_derives = "Debug"
)]
pub struct CloudServersRetry;

#[derive(GraphQLQuery)]
#[graphql(
    schema_path = "schema.graphql",
    query_path = "src/cloud/server/several.graphql",
    response_derives = "Debug, Serialize, PartialEq",
    variables_derives = "Debug"
)]
pub struct CloudServersOrder;

#[derive(GraphQLQuery)]
#[graphql(
    schema_path = "schema.graphql",
    query_path = "src/cloud/account/setup/setups.graphql",
    response_derives = "Debug, Serialize",
    variables_derives = "Debug"
)]
pub struct CloudSetups;
