//! The output schemas that `tools/list` gives allow each null that a tool can return (TRL-001).

use anima_cli::mcp::tools::Tool;
use anima_cli::mcp::tools::link::LinkTool;
use anima_cli::mcp::tools::vpn::VpnTool;
use serde_json::Value;

/// A meaning whose first sentence, outside brackets, says that the field itself can be null.
/// A null inside brackets or in a later sentence is about a member of the field.
fn says_null(meaning: &str) -> bool {
    let mut depth = 0_u32;
    let outside: String = meaning
        .chars()
        .filter(|letter| match letter {
            '(' => {
                depth += 1;
                false
            }
            ')' => {
                depth = depth.saturating_sub(1);
                false
            }
            _ => depth == 0,
        })
        .collect();
    let first = outside.to_lowercase();
    let first = first.split(". ").next().unwrap_or_default();
    let first = first.trim_end_matches('.');
    first.starts_with("null")
        || first.ends_with("or null")
        || first.contains("; null")
        || first.contains(", or null")
}

#[test]
fn trl_001_a_field_that_can_be_null_allows_null() {
    let mut wrong = Vec::new();
    for tool in Tool::all() {
        let definition = tool.definition();
        let Some(Value::Object(fields)) = definition.output.get("properties") else {
            continue;
        };
        for (field, schema) in fields {
            let meaning = schema["description"].as_str().unwrap_or_default();
            let nullable = schema["type"]
                .as_array()
                .is_some_and(|kinds| kinds.iter().any(|kind| kind == "null"));
            if says_null(meaning) && !nullable {
                wrong.push(format!("{}.{field}: {meaning}", definition.name));
            }
        }
    }
    assert!(wrong.is_empty(), "these fields can be null: {wrong:?}");
}

#[test]
fn trl_001_the_link_relay_and_the_vpn_picture_can_be_null() {
    let relay = Tool::Link(LinkTool::Relay).definition().tool();
    let relay = relay.output_schema.expect("an output schema");
    let vpn = Tool::Vpn(VpnTool::Status).definition().tool();
    let vpn = vpn.output_schema.expect("an output schema");
    let both = serde_json::json!(["object", "null"]);
    assert_eq!(relay["properties"]["next"]["type"], both);
    assert_eq!(
        relay["properties"]["moveStartedAt"]["type"],
        serde_json::json!(["string", "null"])
    );
    assert_eq!(vpn["properties"]["vpn"]["type"], both);
}
