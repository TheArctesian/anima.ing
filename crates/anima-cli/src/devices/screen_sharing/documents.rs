//! The screen-sharing documents, typed from K1 at build time (CMD-004).

use graphql_client::GraphQLQuery;

use crate::hub::scalars::DateTime;

#[derive(GraphQLQuery)]
#[graphql(
    schema_path = "schema.graphql",
    query_path = "src/devices/screen_sharing/set_up.graphql",
    response_derives = "Debug, Serialize",
    variables_derives = "Debug"
)]
pub struct ScreenSharingSetUp;

#[derive(GraphQLQuery)]
#[graphql(
    schema_path = "schema.graphql",
    query_path = "src/devices/screen_sharing/status.graphql",
    response_derives = "Debug, Serialize",
    variables_derives = "Debug"
)]
pub struct ScreenSharingStatus;
