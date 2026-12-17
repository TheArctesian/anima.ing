//! Library operations typed from K1.
use graphql_client::GraphQLQuery;
use schemars::JsonSchema;
#[derive(GraphQLQuery)]
#[graphql(
    schema_path = "schema.graphql",
    query_path = "src/library/list.graphql",
    response_derives = "Debug, Serialize",
    variables_derives = "Deserialize, JsonSchema"
)]
pub struct LibraryList;
#[derive(GraphQLQuery)]
#[graphql(
    schema_path = "schema.graphql",
    query_path = "src/library/lookup.graphql",
    response_derives = "Debug, Serialize",
    variables_derives = "Deserialize, JsonSchema"
)]
pub struct LibraryLookup;
#[derive(GraphQLQuery)]
#[graphql(
    schema_path = "schema.graphql",
    query_path = "src/library/save.graphql",
    response_derives = "Debug, Serialize",
    variables_derives = "Deserialize, JsonSchema"
)]
pub struct LibrarySave;
#[derive(GraphQLQuery)]
#[graphql(
    schema_path = "schema.graphql",
    query_path = "src/library/scan.graphql",
    response_derives = "Debug, Serialize",
    variables_derives = "Deserialize, JsonSchema"
)]
pub struct LibraryScan;
#[derive(GraphQLQuery)]
#[graphql(
    schema_path = "schema.graphql",
    query_path = "src/library/notes.graphql",
    response_derives = "Debug, Serialize",
    variables_derives = "Deserialize, JsonSchema"
)]
pub struct LibraryNotes;
#[derive(GraphQLQuery)]
#[graphql(
    schema_path = "schema.graphql",
    query_path = "src/library/annotate.graphql",
    response_derives = "Debug, Serialize",
    variables_derives = "Deserialize, JsonSchema"
)]
pub struct LibraryAnnotate;
#[derive(GraphQLQuery)]
#[graphql(
    schema_path = "schema.graphql",
    query_path = "src/library/links.graphql",
    response_derives = "Debug, Serialize",
    variables_derives = "Deserialize, JsonSchema"
)]
pub struct LibraryImportLinks;
