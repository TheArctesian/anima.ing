//! Inert H111 preparation and reads of the exact retained observation.

use graphql_client::GraphQLQuery;
use serde::Serialize;
use serde_json::Value;

use crate::{
    failure::{Failure, exit},
    hub::{Hub, scalars::DateTime},
    invocation::Invocation,
    output::{Cell, Table},
};

#[derive(GraphQLQuery)]
#[graphql(
    schema_path = "schema.graphql",
    query_path = "src/routes/check_request.graphql",
    response_derives = "Debug, Serialize"
)]
struct PrepareHostingRouteCheck;

#[derive(GraphQLQuery)]
#[graphql(
    schema_path = "schema.graphql",
    query_path = "src/routes/check_request.graphql",
    response_derives = "Debug, Serialize"
)]
struct HostingRouteCheckStatus;

#[derive(Debug, clap::Args)]
pub struct StatusArgs {
    /// The request ID returned by `route check --prepare`.
    id: String,
}

impl StatusArgs {
    /// # Errors
    /// The request is unavailable to this credential or the Hub refused the read.
    pub async fn run(self, invocation: &Invocation) -> Result<(), Failure> {
        let request = status(&invocation.hub()?, self.id).await?;
        invocation.output.data(&request, table)
    }
}

pub(crate) async fn prepare(hub: &Hub, route_id: String) -> Result<Value, Failure> {
    let expected = canonical(&route_id);
    let result = hub
        .run::<PrepareHostingRouteCheck>(prepare_hosting_route_check::Variables { route_id })
        .await?
        .prepare_hosting_route_check;
    project(result, "routeId", &expected)
}

pub(crate) async fn status(hub: &Hub, id: String) -> Result<Value, Failure> {
    let expected = canonical(&id);
    let result = hub
        .run::<HostingRouteCheckStatus>(hosting_route_check_status::Variables { id })
        .await?
        .hosting_route_check_request
        .ok_or_else(|| Failure::NotFound {
            message: "That route check is unavailable to this credential.".into(),
            hint: None,
        })?;
    project(result, "id", &expected)
}

fn canonical(id: &str) -> String {
    uuid::Uuid::parse_str(id).map_or_else(|_| id.to_owned(), |uuid| uuid.to_string())
}

fn project(request: impl Serialize, field: &str, expected: &str) -> Result<Value, Failure> {
    let bad_reply = || Failure::Ended {
        message: "The Hub did not return that exact route check.".into(),
        status: exit::UNAVAILABLE,
    };
    let value = serde_json::to_value(request).map_err(|_| bad_reply())?;
    if value[field].as_str() != Some(expected)
        || (!value["receipt"].is_null() && value["receipt"]["routeId"] != value["routeId"])
    {
        return Err(bad_reply());
    }
    Ok(value)
}

pub(super) fn table(request: &Value) -> Table {
    let mut result = Table::new(vec!["FIELD", "VALUE"]);
    for (label, value) in [
        ("Request", &request["id"]),
        ("Route", &request["routeId"]),
        ("Name", &request["name"]),
        ("State", &request["state"]),
        ("Blocker", &request["blocker"]),
        ("Review", &request["reviewPath"]),
        ("Observation", &request["receipt"]["observation"]),
        ("Checked", &request["receipt"]["checkedAt"]),
        ("Proof", &request["receipt"]["proof"]),
        ("Waits for", &request["receipt"]["waitsFor"]),
    ] {
        if let Some(value) = value.as_str() {
            result.row(vec![label.into(), Cell::new(value)]);
        }
    }
    result
}
