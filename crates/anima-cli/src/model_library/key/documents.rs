//! The model key documents, typed from K1 at build time (CMD-004). No MCP tool uses them:
//! each one returns or changes a secret (MCP-004).

use graphql_client::GraphQLQuery;

use crate::hub::scalars::DateTime;

#[derive(GraphQLQuery)]
#[graphql(
    schema_path = "schema.graphql",
    query_path = "src/model_library/key/state.graphql",
    response_derives = "Debug, Serialize",
    variables_derives = "Debug"
)]
pub struct ModelKeyState;

/// The response holds the value, so it has no `Debug`.
#[derive(GraphQLQuery)]
#[graphql(
    schema_path = "schema.graphql",
    query_path = "src/model_library/key/reveal.graphql",
    response_derives = "Serialize",
    variables_derives = "Debug"
)]
pub struct RevealModelKey;

#[derive(GraphQLQuery)]
#[graphql(
    schema_path = "schema.graphql",
    query_path = "src/model_library/key/rotate.graphql",
    response_derives = "Debug, Serialize",
    variables_derives = "Debug"
)]
pub struct RotateModelKey;

#[derive(GraphQLQuery)]
#[graphql(
    schema_path = "schema.graphql",
    query_path = "src/model_library/key/revoke.graphql",
    response_derives = "Debug, Serialize",
    variables_derives = "Debug"
)]
pub struct RevokeModelKey;
