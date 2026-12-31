//! The structured content of a tool against the output schema that `tools/list` gives
//! (MCP-009, TRL-001). A client refuses content that does not match, so each test that calls a
//! tool also proves the schema.

use serde_json::Value;

/// The JSON Schema type names that `value` satisfies.
fn kinds_of(value: &Value) -> &'static [&'static str] {
    match value {
        Value::Null => &["null"],
        Value::Bool(_) => &["boolean"],
        Value::Number(number) if number.is_i64() || number.is_u64() => &["integer", "number"],
        Value::Number(_) => &["number"],
        Value::String(_) => &["string"],
        Value::Array(_) => &["array"],
        Value::Object(_) => &["object"],
    }
}

/// Each top-level field of `content` whose type `schema` does not allow, as one line each.
pub fn mismatches(schema: &Value, content: &Value) -> Vec<String> {
    let (Some(fields), Some(content)) = (schema["properties"].as_object(), content.as_object())
    else {
        return Vec::new();
    };
    let mut wrong = Vec::new();
    for (name, value) in content {
        let allowed: Vec<&str> = match fields.get(name).map(|field| &field["type"]) {
            Some(Value::String(kind)) => vec![kind.as_str()],
            Some(Value::Array(kinds)) => kinds.iter().filter_map(Value::as_str).collect(),
            _ => continue,
        };
        if !kinds_of(value).iter().any(|kind| allowed.contains(kind)) {
            wrong.push(format!("{name} must be {allowed:?}, is {value}"));
        }
    }
    wrong
}

#[test]
fn trl_001_a_null_needs_a_type_that_allows_null() {
    let schema = serde_json::json!({ "properties": {
        "next": { "type": "object" },
        "moveStartedAt": { "type": ["string", "null"] },
        "count": { "type": "number" },
    } });
    let content = serde_json::json!({ "next": null, "moveStartedAt": null, "count": 3 });
    assert_eq!(
        mismatches(&schema, &content),
        ["next must be [\"object\"], is null"]
    );
}
