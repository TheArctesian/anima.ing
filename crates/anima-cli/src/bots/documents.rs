//! The documents of bots of Code, typed from K1 at build time (CMD-004). `Deserialize` on the
//! make and change variables lets `definition.rs` fill the input from the flags.

use graphql_client::GraphQLQuery;

use crate::hub::scalars::DateTime;

#[derive(GraphQLQuery)]
#[graphql(
    schema_path = "schema.graphql",
    query_path = "src/bots/list.graphql",
    response_derives = "Debug, Serialize, Clone",
    variables_derives = "Debug"
)]
pub struct BotList;

#[derive(GraphQLQuery)]
#[graphql(
    schema_path = "schema.graphql",
    query_path = "src/bots/get.graphql",
    response_derives = "Debug, Serialize, Clone",
    variables_derives = "Debug"
)]
pub struct BotGet;

#[derive(GraphQLQuery)]
#[graphql(
    schema_path = "schema.graphql",
    query_path = "src/bots/triggers.graphql",
    response_derives = "Debug, Serialize",
    variables_derives = "Debug"
)]
pub struct BotTriggers;

#[derive(GraphQLQuery)]
#[graphql(
    schema_path = "schema.graphql",
    query_path = "src/bots/runs.graphql",
    response_derives = "Debug, Serialize",
    variables_derives = "Debug"
)]
pub struct BotRuns;

#[derive(GraphQLQuery)]
#[graphql(
    schema_path = "schema.graphql",
    query_path = "src/bots/make.graphql",
    response_derives = "Debug, Serialize",
    variables_derives = "Debug, Deserialize",
    skip_serializing_none
)]
pub struct BotMake;

#[derive(GraphQLQuery)]
#[graphql(
    schema_path = "schema.graphql",
    query_path = "src/bots/change.graphql",
    response_derives = "Debug, Serialize",
    variables_derives = "Debug, Deserialize",
    skip_serializing_none
)]
pub struct BotChange;

#[derive(GraphQLQuery)]
#[graphql(
    schema_path = "schema.graphql",
    query_path = "src/bots/pause.graphql",
    response_derives = "Debug, Serialize",
    variables_derives = "Debug"
)]
pub struct BotPause;

#[derive(GraphQLQuery)]
#[graphql(
    schema_path = "schema.graphql",
    query_path = "src/bots/resume.graphql",
    response_derives = "Debug, Serialize",
    variables_derives = "Debug"
)]
pub struct BotResume;

#[derive(GraphQLQuery)]
#[graphql(
    schema_path = "schema.graphql",
    query_path = "src/bots/stop.graphql",
    response_derives = "Debug, Serialize",
    variables_derives = "Debug"
)]
pub struct BotStop;

#[derive(GraphQLQuery)]
#[graphql(
    schema_path = "schema.graphql",
    query_path = "src/bots/delete.graphql",
    response_derives = "Debug, Serialize",
    variables_derives = "Debug"
)]
pub struct BotDelete;

#[derive(GraphQLQuery)]
#[graphql(
    schema_path = "schema.graphql",
    query_path = "src/bots/confirm.graphql",
    response_derives = "Debug, Serialize",
    variables_derives = "Debug"
)]
pub struct BotConfirm;

#[derive(GraphQLQuery)]
#[graphql(
    schema_path = "schema.graphql",
    query_path = "src/bots/runner.graphql",
    response_derives = "Debug, Serialize",
    variables_derives = "Debug"
)]
pub struct HubRunnerRead;

#[derive(GraphQLQuery)]
#[graphql(
    schema_path = "schema.graphql",
    query_path = "src/bots/run.graphql",
    response_derives = "Debug, Serialize",
    variables_derives = "Debug"
)]
pub struct BotRun;

#[derive(GraphQLQuery)]
#[graphql(
    schema_path = "schema.graphql",
    query_path = "src/bots/copy_sign_in.graphql",
    response_derives = "Debug, Serialize",
    variables_derives = "Debug",
    skip_serializing_none
)]
pub struct AgentSignInCopy;

#[derive(GraphQLQuery)]
#[graphql(
    schema_path = "schema.graphql",
    query_path = "src/bots/sign_in_sources.graphql",
    response_derives = "Debug, Serialize",
    variables_derives = "Debug"
)]
pub struct AgentSignInSourcesRead;

/// The variables carry the text of local files, so they derive no `Debug`: no log or panic can
/// print them (LOG-007, THR-292).
#[derive(GraphQLQuery)]
#[graphql(
    schema_path = "schema.graphql",
    query_path = "src/bots/import.graphql",
    response_derives = "Debug, Serialize"
)]
pub struct BotImportPreview;

#[derive(GraphQLQuery)]
#[graphql(
    schema_path = "schema.graphql",
    query_path = "src/bots/export.graphql",
    response_derives = "Debug, Serialize",
    variables_derives = "Debug"
)]
pub struct BotExport;
