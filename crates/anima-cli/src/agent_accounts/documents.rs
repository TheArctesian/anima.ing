//! The documents of the accounts of agent programs, typed from K1 at build time (CMD-004).

use graphql_client::GraphQLQuery;

use crate::hub::scalars::DateTime;

#[derive(GraphQLQuery)]
#[graphql(
    schema_path = "schema.graphql",
    query_path = "src/agent_accounts/list.graphql",
    response_derives = "Debug, Serialize",
    variables_derives = "Debug"
)]
pub struct AgentAccountList;

#[derive(GraphQLQuery)]
#[graphql(
    schema_path = "schema.graphql",
    query_path = "src/agent_accounts/rename.graphql",
    response_derives = "Debug, Serialize",
    variables_derives = "Debug"
)]
pub struct AgentAccountRename;

#[derive(GraphQLQuery)]
#[graphql(
    schema_path = "schema.graphql",
    query_path = "src/agent_accounts/default.graphql",
    response_derives = "Debug, Serialize",
    variables_derives = "Debug"
)]
pub struct AgentAccountDefault;

#[derive(GraphQLQuery)]
#[graphql(
    schema_path = "schema.graphql",
    query_path = "src/agent_accounts/test.graphql",
    response_derives = "Debug, Serialize",
    variables_derives = "Debug"
)]
pub struct AgentAccountTest;

/// Its variables have no `Debug`: one of them is the key.
#[derive(GraphQLQuery)]
#[graphql(
    schema_path = "schema.graphql",
    query_path = "src/agent_accounts/add_key.graphql",
    response_derives = "Debug, Serialize"
)]
pub struct AgentAccountAddKey;
