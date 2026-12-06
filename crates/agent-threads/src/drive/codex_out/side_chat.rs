//! Keep only the provider identity and policy evidence for validating a local fork.

use serde_json::{Map, Value, json};

pub(super) fn turn_id(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= 128
        && id
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_'))
}

pub(super) fn keep_receipt(kept: &mut Map<String, Value>, result: &Value) {
    for key in ["model", "modelProvider", "approvalPolicy", "cwd"] {
        if let Some(value) = result[key].as_str().filter(|value| value.len() <= 8192) {
            kept.insert(key.to_owned(), Value::from(value));
        }
    }
    keep_sandbox(kept, &result["sandbox"]);
    if let Some([root]) = result["runtimeWorkspaceRoots"]
        .as_array()
        .map(Vec::as_slice)
        && let Some(root) = root.as_str().filter(|root| root.len() <= 8192)
    {
        kept.insert("runtimeWorkspaceRoots".to_owned(), json!([root]));
    }
    if result.get("goal").is_some() {
        kept.insert(
            "goal".to_owned(),
            if result["goal"].is_null() {
                Value::Null
            } else {
                Value::Bool(true)
            },
        );
    }
    if let Some(config) = result["config"].as_object() {
        let inactive = config.get("mcp_servers").is_none_or(|servers| {
            servers
                .as_object()
                .is_some_and(|entries| entries.values().all(|server| server["enabled"] == false))
        });
        kept.insert("sideChatToolsInactive".to_owned(), Value::Bool(inactive));
        kept.insert(
            "writableForkLocal".to_owned(),
            Value::Bool(local_fork_config(config)),
        );
    }
    if let Some(thread) = kept.get_mut("thread").and_then(Value::as_object_mut) {
        keep_boundary(thread, &result["thread"]);
    }
}

fn keep_sandbox(kept: &mut Map<String, Value>, raw: &Value) {
    let Some(kind) = raw["type"].as_str() else {
        return;
    };
    let mut sandbox = json!({"type": kind, "networkAccess": raw["networkAccess"].as_bool()});
    if kind == "workspaceWrite" {
        for key in ["excludeTmpdirEnvVar", "excludeSlashTmp"] {
            sandbox[key] = json!(raw[key].as_bool());
        }
        if raw["writableRoots"].as_array().is_some_and(Vec::is_empty) {
            sandbox["writableRoots"] = json!([]);
        }
    }
    kept.insert("sandbox".to_owned(), sandbox);
}

fn local_fork_config(config: &Map<String, Value>) -> bool {
    config
        .get("mcp_servers")
        .is_some_and(|value| value.is_null() || value.as_object().is_some_and(Map::is_empty))
        && config
            .get("experimental_thread_store")
            .is_some_and(Value::is_null)
        && config
            .get("experimental_thread_store_endpoint")
            .is_some_and(Value::is_null)
        && config.get("otel").is_none_or(|otel| {
            otel["log_user_prompt"].is_null() || otel["log_user_prompt"] == false
        })
}

fn keep_boundary(kept: &mut Map<String, Value>, thread: &Value) {
    let Some(parent) = thread["forkedFromId"].as_str().filter(|id| turn_id(id)) else {
        return;
    };
    kept.insert("forkedFromId".to_owned(), Value::from(parent));
    if let Some(last) = thread["turns"].as_array().and_then(|turns| turns.last())
        && let Some(id) = last["id"].as_str().filter(|id| turn_id(id))
        && last["status"] == "completed"
    {
        kept.insert(
            "turns".to_owned(),
            json!([{"id": id, "status": "completed"}]),
        );
    }
}
