use graphql_client::GraphQLQuery;

#[derive(GraphQLQuery)]
#[graphql(
    schema_path = "schema.graphql",
    query_path = "src/hosting/machine/identity.graphql",
    response_derives = "Debug, Serialize",
    variables_derives = "Debug"
)]
pub(super) struct HostingMachineIdentity;

#[derive(GraphQLQuery)]
#[graphql(
    schema_path = "schema.graphql",
    query_path = "src/hosting/machine/models.graphql",
    response_derives = "Debug, Serialize",
    variables_derives = "Debug"
)]
pub(super) struct HostingMachineModels;

#[derive(GraphQLQuery)]
#[graphql(
    schema_path = "schema.graphql",
    query_path = "src/hosting/machine/storage.graphql",
    response_derives = "Debug, Serialize",
    variables_derives = "Debug"
)]
pub(super) struct HostingMachineStorage;

#[derive(GraphQLQuery)]
#[graphql(
    schema_path = "schema.graphql",
    query_path = "src/hosting/machine/routes.graphql",
    response_derives = "Debug, Serialize",
    variables_derives = "Debug"
)]
pub(super) struct HostingMachineRoutes;
