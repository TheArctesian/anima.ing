//! The application inventory projection is shared with the application CLI (H78).

use rmcp::model::JsonObject;
use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::Value;

use crate::applications::{
    Shown,
    reading::{self, Filter},
    rows::Kind,
};
use crate::hub::Hub;
use crate::mcp::arguments::{Page, json, parse};
use crate::mcp::catalogue::Access;
use crate::mcp::definition::{Definition, Effect};
use crate::mcp::outcome::ToolError;

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct ListInput {
    /// The device's ID or exact name. With no device, read the SSH-enabled machines.
    device: Option<String>,
    /// Case-insensitive substring of an application or member container name.
    search: Option<String>,
    /// Select managed applications, unmanaged projects, or standalone containers.
    kind: Option<Kind>,
    /// Number of applications to return, 1 to 100 (default 25).
    limit: Option<u32>,
    /// The nextCursor of a previous list with these filters.
    after: Option<String>,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct GetInput {
    /// The device's ID or exact name.
    device: String,
    /// Exact selectionId from the application list for this device.
    selection_id: String,
}

pub(in crate::mcp::tools::devices) fn list_definition() -> Definition {
    Definition::new::<ListInput>(
        "anima_application_list", Access::Read, Effect::Reads,
        "Read applications observed by Docker on one or more machines. Managed applications have \
         an Anima ID. Unmanaged Compose projects and standalone containers have separate selection \
         IDs. If a machine can't be read, the result lists the failure and retains the readable machines. \
         A whole unmanaged project includes the machine-reported adoption flag, or null when unknown. \
         Results are current inventory; nextCursor is a position in the filtered list. \
         Call anima_application_get with a device and selectionId for an exact row.",
    ).returns(&[
        ("applications", "array", "Application rows with deviceId, selectionId, kind, observed state, member counts and safe container membership."),
        ("complete", "boolean", "True if each targeted machine returned inventory."),
        ("errors", "array", "Unreadable machines with deviceId, code and reason."),
        ("count", "integer", "Number of matching application rows from readable machines."),
        ("nextCursor", "string", "Position of the next page, when available."),
    ])
}

pub(in crate::mcp::tools::devices) fn get_definition() -> Definition {
    Definition::new::<GetInput>(
        "anima_application_get", Access::Read, Effect::Reads,
        "Read one exact application selection on one device. The selectionId comes from \
         anima_application_list. Returns current safe membership, state and the machine-reported adoption flag for a whole unmanaged project. For operator-only details \
         such as raw logs, use the operator's supported application workflow.",
    ).returns(&[("application", "object", "One application row with its device, selectionId, kind, observed state, counts, and member identities.")])
}

pub(in crate::mcp::tools::devices) async fn list(
    hub: &Hub,
    arguments: Option<JsonObject>,
) -> Result<Value, ToolError> {
    let args: ListInput = parse(arguments)?;
    let page = Page {
        limit: args.limit,
        after: args.after,
    };
    let filter = Filter {
        device: args.device,
        search: args.search,
        kind: args.kind,
    };
    let answer = reading::list(
        hub,
        filter,
        usize::try_from(page.size()).expect("bounded page size"),
        page.after.as_deref(),
    )
    .await?;
    Ok(json(&answer))
}

pub(in crate::mcp::tools::devices) async fn get(
    hub: &Hub,
    arguments: Option<JsonObject>,
) -> Result<Value, ToolError> {
    let args: GetInput = parse(arguments)?;
    let application = reading::show(hub, &args.device, &args.selection_id).await?;
    Ok(json(&Shown { application }))
}
