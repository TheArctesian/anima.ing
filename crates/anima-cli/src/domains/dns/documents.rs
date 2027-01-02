//! The variables of `DnsConnect` hold the token of a person's DNS account, so they derive no
//! `Debug` (CMD-014, LOG-007).

use graphql_client::GraphQLQuery;

use crate::hub::scalars::DateTime;

#[derive(GraphQLQuery)]
#[graphql(
    schema_path = "schema.graphql",
    query_path = "src/domains/dns/documents.graphql",
    response_derives = "Debug, Serialize, Clone"
)]
pub struct DnsProviders;

#[derive(GraphQLQuery)]
#[graphql(
    schema_path = "schema.graphql",
    query_path = "src/domains/dns/documents.graphql",
    response_derives = "Debug, Serialize, Clone"
)]
pub struct DnsAccounts;

#[derive(GraphQLQuery)]
#[graphql(
    schema_path = "schema.graphql",
    query_path = "src/domains/dns/documents.graphql",
    response_derives = "Debug, Serialize, Clone"
)]
pub struct DnsDomains;

#[derive(GraphQLQuery)]
#[graphql(
    schema_path = "schema.graphql",
    query_path = "src/domains/dns/documents.graphql",
    response_derives = "Debug, Serialize, Clone"
)]
pub struct DnsRecords;

#[derive(GraphQLQuery)]
#[graphql(
    schema_path = "schema.graphql",
    query_path = "src/domains/dns/documents.graphql",
    response_derives = "Debug, Serialize, Clone"
)]
pub struct DnsChanges;

#[derive(GraphQLQuery)]
#[graphql(
    schema_path = "schema.graphql",
    query_path = "src/domains/dns/documents.graphql",
    response_derives = "Debug, Serialize, Clone"
)]
pub struct DnsChange;

#[derive(GraphQLQuery)]
#[graphql(
    schema_path = "schema.graphql",
    query_path = "src/domains/dns/documents.graphql",
    response_derives = "Debug, Serialize, Clone"
)]
pub struct DnsConnect;

#[derive(GraphQLQuery)]
#[graphql(
    schema_path = "schema.graphql",
    query_path = "src/domains/dns/documents.graphql",
    response_derives = "Debug, Serialize, Clone"
)]
pub struct DnsDisconnect;

#[derive(GraphQLQuery)]
#[graphql(
    schema_path = "schema.graphql",
    query_path = "src/domains/dns/documents.graphql",
    response_derives = "Debug, Serialize, Clone"
)]
pub struct DnsChangePrepare;

#[derive(GraphQLQuery)]
#[graphql(
    schema_path = "schema.graphql",
    query_path = "src/domains/dns/documents.graphql",
    response_derives = "Debug, Serialize, Clone",
    variables_derives = "Clone"
)]
pub struct DnsChangeApprove;
