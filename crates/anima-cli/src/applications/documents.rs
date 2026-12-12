use graphql_client::GraphQLQuery;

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
