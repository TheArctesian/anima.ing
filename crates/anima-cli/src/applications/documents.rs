use graphql_client::GraphQLQuery;

use crate::hub::scalars::DateTime;

#[derive(GraphQLQuery)]
#[graphql(
    schema_path = "schema.graphql",
    query_path = "src/applications/inventory.graphql",
    response_derives = "Debug, Serialize",
    variables_derives = "Debug"
)]
pub struct ApplicationInventory;

#[derive(GraphQLQuery)]
#[graphql(
    schema_path = "schema.graphql",
    query_path = "src/applications/machines.graphql",
    response_derives = "Debug, Serialize",
    variables_derives = "Debug"
)]
pub struct ApplicationMachines;

#[derive(GraphQLQuery)]
#[graphql(
    schema_path = "schema.graphql",
    query_path = "src/applications/removal.graphql",
    response_derives = "Debug, Serialize",
    variables_derives = "Debug"
)]
pub(super) struct RemovalPlanMembers;

#[derive(GraphQLQuery)]
#[graphql(
    schema_path = "schema.graphql",
    query_path = "src/applications/removal.graphql",
    response_derives = "Debug, Serialize",
    variables_derives = "Debug"
)]
pub(super) struct RemovalPlanRoutes;

#[derive(GraphQLQuery)]
#[graphql(
    schema_path = "schema.graphql",
    query_path = "src/applications/history.graphql",
    response_derives = "Debug, Serialize",
    variables_derives = "Debug"
)]
pub struct ApplicationHistory;

#[derive(GraphQLQuery)]
#[graphql(
    schema_path = "schema.graphql",
    query_path = "src/applications/history_summary.graphql",
    response_derives = "Debug, Serialize",
    variables_derives = "Debug"
)]
pub struct ApplicationHistorySummary;

#[derive(GraphQLQuery)]
#[graphql(
    schema_path = "schema.graphql",
    query_path = "src/applications/configuration.graphql",
    response_derives = "Debug, Serialize",
    variables_derives = "Debug"
)]
pub(super) struct ApplicationConfiguration;

#[derive(GraphQLQuery)]
#[graphql(
    schema_path = "schema.graphql",
    query_path = "src/applications/history_legacy.graphql",
    response_derives = "Debug, Serialize",
    variables_derives = "Debug"
)]
pub struct LegacyApplicationHistory;

#[derive(GraphQLQuery)]
#[graphql(
    schema_path = "schema.graphql",
    query_path = "src/applications/history_summary_legacy.graphql",
    response_derives = "Debug, Serialize",
    variables_derives = "Debug"
)]
pub struct LegacyApplicationHistorySummary;
