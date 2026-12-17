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

#[derive(GraphQLQuery)]
#[graphql(
    schema_path = "schema.graphql",
    query_path = "src/library/collection/connections.graphql",
    response_derives = "Debug, Serialize",
    variables_derives = "Deserialize, JsonSchema"
)]
pub struct LibraryConnections;

#[derive(GraphQLQuery)]
#[graphql(
    schema_path = "schema.graphql",
    query_path = "src/library/collection/incoming.graphql",
    response_derives = "Debug, Serialize",
    variables_derives = "Deserialize, JsonSchema"
)]
pub struct LibraryIncoming;

#[derive(GraphQLQuery)]
#[graphql(
    schema_path = "schema.graphql",
    query_path = "src/library/collection/films.graphql",
    response_derives = "Debug, Serialize",
    variables_derives = "Deserialize, JsonSchema"
)]
pub struct LibraryFilms;

#[derive(GraphQLQuery)]
#[graphql(
    schema_path = "schema.graphql",
    query_path = "src/library/collection/regions.graphql",
    response_derives = "Debug, Serialize",
    variables_derives = "Deserialize, JsonSchema"
)]
pub struct LibraryRegions;

#[derive(GraphQLQuery)]
#[graphql(
    schema_path = "schema.graphql",
    query_path = "src/library/collection/search.graphql",
    response_derives = "Debug, Serialize",
    variables_derives = "Deserialize, JsonSchema"
)]
pub struct LibrarySearch;

#[derive(GraphQLQuery)]
#[graphql(
    schema_path = "schema.graphql",
    query_path = "src/library/collection/film.graphql",
    response_derives = "Debug, Serialize",
    variables_derives = "Deserialize, JsonSchema"
)]
pub struct LibraryFilm;

#[derive(GraphQLQuery)]
#[graphql(
    schema_path = "schema.graphql",
    query_path = "src/library/collection/connection.graphql",
    response_derives = "Debug, Serialize",
    variables_derives = "Deserialize, JsonSchema"
)]
pub struct LibraryConnection;
#[derive(GraphQLQuery)]
#[graphql(
    schema_path = "schema.graphql",
    query_path = "src/library/collection/correct.graphql",
    response_derives = "Debug, Serialize",
    variables_derives = "Deserialize, JsonSchema"
)]
pub struct LibraryCorrect;
