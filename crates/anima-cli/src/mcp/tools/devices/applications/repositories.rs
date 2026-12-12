//! Repository and branch metadata under the existing Projects authority (H86).

use rmcp::model::JsonObject;
use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::{Value, json};
use uuid::Uuid;

use crate::{
    applications::repositories,
    hub::Hub,
    mcp::{
        arguments::{json, parse},
        catalogue::Access,
        definition::{Definition, Effect},
        outcome::ToolError,
    },
};

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Input {
    /// Exact repository ID from this tool. With a repository ID, list observed branch SHAs.
    #[schemars(with = "Option<String>")]
    repository: Option<Uuid>,
    /// Cursor from the same list and repository.
    after: Option<String>,
}

pub(in crate::mcp::tools::devices) fn definition() -> Definition {
    Definition::new::<Input>(
        "anima_application_repositories",
        Access::Read,
        Effect::Reads,
        "List ready repositories from authorized Projects. Supply the exact repository ID to read one page of branch names with observed commit SHAs. Inspect freshness before choosing a commit. A person submits the existing Compose deployment.",
    )
    .returns(&[
        ("choices", "object", "Repository IDs and display names, with the next project-page cursor."),
        ("branchPage", "object", "One exact repository ID, branch names and SHAs, observed timestamp, stale flag, and next branch-page cursor."),
    ])
}

pub(in crate::mcp::tools::devices) async fn call(
    hub: &Hub,
    arguments: Option<JsonObject>,
) -> Result<Value, ToolError> {
    let input: Input = parse(arguments)?;
    if let Some(repository) = input.repository {
        let page = repositories::branches(hub, repository, input.after).await?;
        return Ok(json!({ "branchPage": json(&page) }));
    }
    let page = repositories::choices(hub, input.after).await?;
    Ok(json!({ "choices": json(&page) }))
}
