//! What a finished tool item of Codex gave as its output.

use serde_json::Value;

use crate::drive::text_of;

/// The output of a command or a patch is its `aggregatedOutput`. Codex sends none for an MCP call:
/// its output is the text of its result, else its structured content, else the message of its
/// error (THR-295).
pub(super) fn of(item: &Value) -> String {
    if item["type"] != "mcpToolCall" {
        return text_of(&item["aggregatedOutput"]);
    }
    let result = &item["result"];
    let texts: Vec<&str> = result["content"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|block| block["text"].as_str())
        .collect();
    if !texts.is_empty() {
        return texts.join("\n");
    }
    if !result["structuredContent"].is_null() {
        return result["structuredContent"].to_string();
    }
    text_of(&item["error"]["message"])
}
