//! The connected providers of cloud models (MGW-016). No tool takes a key (MCP-004), and only a
//! person connects a provider or chooses its models (MGW-022).

use rmcp::model::JsonObject;
use serde_json::{Value, json};

use super::ListInput;
use crate::{
    hub::Hub,
    mcp::{
        arguments::parse,
        catalogue::Access,
        definition::{Definition, Effect},
        outcome::ToolError,
    },
    model_gateway,
};

pub(super) fn definition() -> Definition {
    Definition::new::<ListInput>(
        "anima_gateway_list",
        Access::Read,
        Effect::Reads,
        "Lists the operator's connected providers of cloud models. Only the operator connects one, \
         with `anima gateway connect`; never ask for a key.",
    )
    .returns(&[(
        "providers",
        "array",
        "name, kind, place, connectedAt, and models: the models that the operator offers.",
    )])
}

pub(super) async fn list(hub: &Hub, arguments: Option<JsonObject>) -> Result<Value, ToolError> {
    let _: ListInput = parse(arguments)?;
    Ok(json!({ "providers": model_gateway::upstreams(hub).await? }))
}
