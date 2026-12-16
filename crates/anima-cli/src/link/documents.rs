//! `LinkInvite` derives neither `Debug` nor `Serialize`: its answer holds an invite (CMD-014).

use graphql_client::GraphQLQuery;

use crate::hub::scalars::{DateTime, IpAddr};

#[derive(GraphQLQuery)]
#[graphql(
    schema_path = "schema.graphql",
    query_path = "src/link/devices.graphql",
    response_derives = "Debug, Serialize"
)]
pub struct LinkDevices;

#[derive(GraphQLQuery)]
#[graphql(schema_path = "schema.graphql", query_path = "src/link/invite.graphql")]
pub struct LinkInvite;

#[derive(GraphQLQuery)]
#[graphql(
    schema_path = "schema.graphql",
    query_path = "src/link/install.graphql"
)]
pub struct LinkInstall;

#[derive(GraphQLQuery)]
#[graphql(
    schema_path = "schema.graphql",
    query_path = "src/link/relay.graphql",
    response_derives = "Debug, Serialize"
)]
pub struct LinkRelay;

#[derive(GraphQLQuery)]
#[graphql(
    schema_path = "schema.graphql",
    query_path = "src/link/revoke.graphql",
    response_derives = "Debug, Serialize",
    variables_derives = "Debug"
)]
pub struct LinkRevoke;

#[derive(GraphQLQuery)]
#[graphql(
    schema_path = "schema.graphql",
    query_path = "src/link/android.graphql",
    response_derives = "Debug, Serialize"
)]
pub struct LinkAndroid;

#[derive(GraphQLQuery)]
#[graphql(schema_path = "schema.graphql", query_path = "src/link/invite.graphql")]
pub struct LinkExit;
