//! The documents of workstreams, typed from K1 at build time (CMD-004). `Deserialize` on the make
//! and change variables lets `definition.rs` fill the input from the flags.

use graphql_client::GraphQLQuery;

use crate::hub::scalars::DateTime;

#[derive(GraphQLQuery)]
#[graphql(
    schema_path = "schema.graphql",
    query_path = "src/workstreams/list.graphql",
    response_derives = "Debug, Serialize, Clone",
    variables_derives = "Debug"
)]
pub struct WorkstreamList;

#[derive(GraphQLQuery)]
#[graphql(
    schema_path = "schema.graphql",
    query_path = "src/workstreams/get.graphql",
    response_derives = "Debug, Serialize, Clone",
    variables_derives = "Debug"
)]
pub struct WorkstreamGet;

#[derive(GraphQLQuery)]
#[graphql(
    schema_path = "schema.graphql",
    query_path = "src/workstreams/scope.graphql",
    response_derives = "Debug, Serialize, Clone",
    variables_derives = "Debug"
)]
pub struct WorkstreamScope;

#[derive(GraphQLQuery)]
#[graphql(
    schema_path = "schema.graphql",
    query_path = "src/workstreams/make.graphql",
    response_derives = "Debug, Serialize, Clone",
    variables_derives = "Debug, Deserialize",
    skip_serializing_none
)]
pub struct WorkstreamMake;

#[derive(GraphQLQuery)]
#[graphql(
    schema_path = "schema.graphql",
    query_path = "src/workstreams/change.graphql",
    response_derives = "Debug, Serialize, Clone",
    variables_derives = "Debug, Deserialize",
    skip_serializing_none
)]
pub struct WorkstreamChange;

#[derive(GraphQLQuery)]
#[graphql(
    schema_path = "schema.graphql",
    query_path = "src/workstreams/state.graphql",
    response_derives = "Debug, Serialize, Clone",
    variables_derives = "Debug"
)]
pub struct WorkstreamSetState;

#[derive(GraphQLQuery)]
#[graphql(
    schema_path = "schema.graphql",
    query_path = "src/workstreams/delete.graphql",
    response_derives = "Debug, Serialize, Clone",
    variables_derives = "Debug"
)]
pub struct WorkstreamDelete;

#[derive(GraphQLQuery)]
#[graphql(
    schema_path = "schema.graphql",
    query_path = "src/workstreams/piece_add.graphql",
    response_derives = "Debug, Serialize, Clone",
    variables_derives = "Debug",
    skip_serializing_none
)]
pub struct WorkstreamPieceAdd;

#[derive(GraphQLQuery)]
#[graphql(
    schema_path = "schema.graphql",
    query_path = "src/workstreams/piece_decide.graphql",
    response_derives = "Debug, Serialize, Clone",
    variables_derives = "Debug"
)]
pub struct WorkstreamPieceDecide;

#[derive(GraphQLQuery)]
#[graphql(
    schema_path = "schema.graphql",
    query_path = "src/workstreams/piece_order.graphql",
    response_derives = "Debug, Serialize, Clone",
    variables_derives = "Debug"
)]
pub struct WorkstreamPieceOrder;

#[derive(GraphQLQuery)]
#[graphql(
    schema_path = "schema.graphql",
    query_path = "src/workstreams/piece_link.graphql",
    response_derives = "Debug, Serialize, Clone",
    variables_derives = "Debug",
    skip_serializing_none
)]
pub struct WorkstreamPieceLink;

#[derive(GraphQLQuery)]
#[graphql(
    schema_path = "schema.graphql",
    query_path = "src/workstreams/question_decide.graphql",
    response_derives = "Debug, Serialize, Clone",
    variables_derives = "Debug",
    skip_serializing_none
)]
pub struct WorkstreamQuestionDecide;

#[derive(GraphQLQuery)]
#[graphql(
    schema_path = "schema.graphql",
    query_path = "src/workstreams/tell.graphql",
    response_derives = "Debug, Serialize, Clone",
    variables_derives = "Debug",
    skip_serializing_none
)]
pub struct WorkstreamTell;

#[derive(GraphQLQuery)]
#[graphql(
    schema_path = "schema.graphql",
    query_path = "src/workstreams/stop.graphql",
    response_derives = "Debug, Serialize, Clone",
    variables_derives = "Debug"
)]
pub struct WorkstreamStop;
