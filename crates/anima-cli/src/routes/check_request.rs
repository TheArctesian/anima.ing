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
    query_path = "src/routes/check_status.graphql",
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
    let id = value["id"].as_str().ok_or_else(bad_reply)?;
    let uuid = uuid::Uuid::parse_str(id).map_err(|_| bad_reply())?;
    if id != uuid.to_string()
        || value["reviewPath"].as_str() != Some(format!("/hosting/routes/check/{uuid}").as_str())
        || value[field].as_str() != Some(expected)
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
        ("Revision", &request["revision"]),
        ("Expires", &request["expiresAt"]),
        ("Route", &request["routeId"]),
        ("Name", &request["name"]),
        ("Application", &request["applicationId"]),
        ("Machine", &request["deviceId"]),
        ("Route type", &request["kind"]),
        ("Access", &request["access"]),
        ("Application port", &request["port"]),
        ("Listen port", &request["listenPort"]),
        ("Protocol", &request["protocol"]),
        ("Proof rule", &request["rule"]),
        ("State", &request["state"]),
        ("Blocker", &request["blocker"]),
        ("Review", &request["reviewPath"]),
        ("Observation", &request["receipt"]["observation"]),
        ("Checked", &request["receipt"]["checkedAt"]),
        ("Proof", &request["receipt"]["proof"]),
        (
            "Consecutive unsuccessful checks",
            &request["receipt"]["failedReads"],
        ),
        ("Waits for", &request["receipt"]["waitsFor"]),
    ] {
        let cell = match value {
            Value::String(text) => Cell::new(text),
            Value::Number(number) => Cell::new(&number.to_string()),
            _ => continue,
        };
        result.row(vec![label.into(), cell]);
    }
    result
}
