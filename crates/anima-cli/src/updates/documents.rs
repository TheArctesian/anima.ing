//! The GraphQL documents of `anima update` (R-900 item 3).

use graphql_client::GraphQLQuery;

use crate::hub::scalars::DateTime;

#[derive(GraphQLQuery)]
#[graphql(
    schema_path = "schema.graphql",
    query_path = "src/updates/status.graphql",
    response_derives = "Debug, Serialize",
    variables_derives = "Debug"
)]
pub struct UpdateStatus;

#[derive(GraphQLQuery)]
#[graphql(
    schema_path = "schema.graphql",
    query_path = "src/updates/status.graphql",
    response_derives = "Debug, Serialize",
    variables_derives = "Debug"
)]
pub struct DeviceUpdateStatus;

#[derive(GraphQLQuery)]
#[graphql(
    schema_path = "schema.graphql",
    query_path = "src/updates/rollouts.graphql",
    response_derives = "Debug, Serialize",
    variables_derives = "Debug"
)]
pub struct RolloutStart;

#[derive(GraphQLQuery)]
#[graphql(
    schema_path = "schema.graphql",
    query_path = "src/updates/rollouts.graphql",
    response_derives = "Debug, Serialize",
    variables_derives = "Debug"
)]
pub struct RolloutPause;

#[derive(GraphQLQuery)]
#[graphql(
    schema_path = "schema.graphql",
    query_path = "src/updates/rollouts.graphql",
    response_derives = "Debug, Serialize",
    variables_derives = "Debug"
)]
pub struct RolloutStop;

#[derive(GraphQLQuery)]
#[graphql(
    schema_path = "schema.graphql",
    query_path = "src/updates/rollouts.graphql",
    response_derives = "Debug, Serialize",
    variables_derives = "Debug"
)]
pub struct RolloutRollBack;

#[derive(GraphQLQuery)]
#[graphql(
    schema_path = "schema.graphql",
    query_path = "src/updates/machines.graphql",
    response_derives = "Debug, Serialize",
    variables_derives = "Debug"
)]
pub struct DeviceUpdateHold;

#[derive(GraphQLQuery)]
#[graphql(
    schema_path = "schema.graphql",
    query_path = "src/updates/machines.graphql",
    response_derives = "Debug, Serialize",
    variables_derives = "Debug"
)]
pub struct DeviceUpdateTryAgain;

#[derive(GraphQLQuery)]
#[graphql(
    schema_path = "schema.graphql",
    query_path = "src/updates/setting.graphql",
    response_derives = "Debug, Serialize",
    variables_derives = "Debug"
)]
pub struct UpdateSettingSet;

#[derive(GraphQLQuery)]
#[graphql(
    schema_path = "schema.graphql",
    query_path = "src/updates/plan.graphql",
    response_derives = "Debug, Serialize",
    variables_derives = "Debug"
)]
pub struct UpdatePlan;
