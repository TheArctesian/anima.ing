//! LM Studio v1 reports the weights once and context per loaded instance.
use super::{STUDIO, context, local_metadata, query};
use serde_json::{Value, json};

pub(super) async fn inventory() -> Option<Vec<Value>> {
    if let Some(list) = query(STUDIO, "/api/v1/models", None).await
        && let Some(models) = list["models"].as_array()
    {
        return Some(models.iter().flat_map(rows).take(128).collect());
    }
    let list = query(STUDIO, "/api/v0/models", None).await?;
    Some(
        list["data"]
            .as_array()?
            .iter()
            .filter_map(legacy)
            .take(128)
            .collect(),
    )
}

pub(super) fn rows(model: &Value) -> Vec<Value> {
    let Some(instances) = model["loaded_instances"].as_array() else {
        return vec![];
    };
    if !local_metadata(model) || model["type"] != "llm" {
        return vec![];
    }
    if instances.is_empty() {
        return row(model, None).into_iter().collect();
    }
    instances
        .iter()
        .filter(|v| local_metadata(v))
        .filter_map(|v| row(model, Some(v)))
        .take(128)
        .collect()
}

fn row(model: &Value, instance: Option<&Value>) -> Option<Value> {
    let id = match instance {
        Some(v) => v["id"].as_str()?,
        None => model["key"].as_str()?,
    };
    let maximum = context::tokens(&model["max_context_length"]);
    let active = instance.and_then(|v| context::tokens(&v["config"]["context_length"]));
    let mut capabilities = Vec::new();
    if model["capabilities"]["trained_for_tool_use"] == true {
        capabilities.push("tool_use");
    }
    if model["capabilities"]["vision"] == true {
        capabilities.push("vision");
    }
    Some(json!({
        "id":format!("@lmstudio/{id}"),"runtime":"LM Studio",
        "bytes":model["size_bytes"],"maxContext":maximum,
        "context":context::effective(active,maximum),"loaded":instance.is_some(),
        "capabilities":capabilities
    }))
}

pub(super) fn legacy(m: &Value) -> Option<Value> {
    let id = m["id"].as_str()?;
    if !local_metadata(m)
        || !matches!(m["type"].as_str(), Some("llm" | "vlm"))
        || !matches!(
            m["state"].as_str(),
            Some("loaded" | "not-loaded" | "unloaded")
        )
    {
        return None;
    }
    let maximum = context::tokens(&m["max_context_length"]);
    let active = (m["state"] == "loaded")
        .then(|| context::tokens(&m["loaded_context_length"]))
        .flatten();
    Some(json!({
        "id":format!("@lmstudio/{id}"),"runtime":"LM Studio",
        "bytes":m["size_bytes"], "maxContext":maximum,
        "context":context::effective(active, maximum),"loaded":m["state"]=="loaded",
        "capabilities":m["capabilities"]
    }))
}

#[test]
fn local_agent_studio_weights_and_active_windows() {
    let mut model = json!({
        "type":"llm","key":"qwen3.8-27b","size_bytes":19_771_509_664_u64,
        "max_context_length":262_144,"capabilities":{"trained_for_tool_use":true,"vision":false},
        "loaded_instances":[{"id":"qwen3.8-27b","engine":"llama.cpp","config":{"context_length":4096}}]
    });
    assert_eq!(
        rows(&model),
        vec![json!({
            "id":"@lmstudio/qwen3.8-27b","runtime":"LM Studio","bytes":19_771_509_664_u64,
            "maxContext":262_144,"context":4096,"loaded":true,"capabilities":["tool_use"]
        })]
    );
    model["loaded_instances"] =
        json!([{"id":"alias","config":{"context_length":8192}},{"id":"remote","remote":true}]);
    let loaded = rows(&model);
    assert_eq!(loaded.len(), 1);
    assert_eq!(loaded[0]["id"], "@lmstudio/alias");
    assert_eq!(loaded[0]["context"], 8192);
    model["loaded_instances"] = json!([]);
    assert_eq!(rows(&model)[0]["loaded"], false);
    assert_eq!(rows(&model)[0]["context"], 262_144);
    model["remote_host"] = json!("elsewhere");
    assert_eq!(rows(&model), Vec::<Value>::new());
    assert_eq!(
        rows(&json!({"type":"embedding","key":"embed","loaded_instances":[]})),
        Vec::<Value>::new()
    );
}
