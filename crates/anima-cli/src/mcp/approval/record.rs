//! What the audit log keeps of a destructive call that ran without a question (MCP-026): the tool,
//! the MCP client's name and the arguments as the question of MCP-013 would show them.

use base64::{Engine as _, engine::general_purpose::URL_SAFE_NO_PAD};
use reqwest::header::HeaderValue;
use rmcp::model::JsonObject;
use serde_json::json;

use super::question::{MAX_VALUES, lines};
use crate::mcp::definition::Definition;
use crate::output::text::clean;

/// The most bytes that the argument lines take, so that the header passes any proxy.
const BUDGET: usize = 3_000;

const CLIENT_CAP: usize = 100;

/// The header value for the hub. Arguments over the limits are counted, not dropped in silence.
///
/// # Panics
/// Never: base64url text is always a header value.
#[must_use]
pub fn described(
    definition: &Definition,
    arguments: Option<&JsonObject>,
    client: &str,
) -> HeaderValue {
    let mut kept = lines(definition, arguments);
    let given = kept.len();
    let mut room = BUDGET;
    let fitting = (kept.iter().take(MAX_VALUES))
        .take_while(|line| {
            let fits = line.len() <= room;
            room = room.saturating_sub(line.len());
            fits
        })
        .count();
    kept.truncate(fitting);
    if fitting < given {
        kept.push(format!("({} more values)", given - fitting));
    }
    let client: String = clean(client).chars().take(CLIENT_CAP).collect();
    let call = json!({ "tool": definition.name, "client": client, "arguments": kept });
    HeaderValue::from_str(&URL_SAFE_NO_PAD.encode(call.to_string()))
        .expect("base64url text is a header value")
}

#[cfg(test)]
mod tests {
    use serde_json::Value;

    use super::*;
    use crate::mcp::tools::catalogue;

    fn read(arguments: Value, client: &str) -> Value {
        let catalogue = catalogue();
        let tool = catalogue
            .iter()
            .find(|entry| entry.name == "anima_check_delete");
        let Value::Object(arguments) = arguments else {
            unreachable!("an object")
        };
        let definition = &tool.expect("the tool").definition;
        let value = described(definition, Some(&arguments), client);
        assert!(value.len() < 8 * 1024, "the hub's limit: {}", value.len());
        let text = URL_SAFE_NO_PAD.decode(value.as_bytes()).expect("base64url");
        serde_json::from_slice(&text).expect("JSON")
    }

    #[test]
    fn mcp_026_the_record_names_the_tool_the_client_and_the_cleaned_arguments() {
        let call = read(
            json!({ "check": "web\u{202e}\n1", "password": "hunter2" }),
            "claude-code",
        );
        assert_eq!(call["tool"], "anima_check_delete");
        assert_eq!(call["client"], "claude-code");
        let lines = call["arguments"].as_array().expect("lines");
        assert_eq!(lines.len(), 2);
        let text = call.to_string();
        assert!(text.contains("web") && !text.contains("hunter2"), "{text}");
        assert!(!text.contains('\u{202e}'), "{text}");
    }

    #[test]
    fn mcp_026_arguments_over_the_limits_are_counted() {
        let many: Vec<String> = (0..60).map(|_| "é".repeat(200)).collect();
        let call = read(json!({ "check": many }), &"c".repeat(300));
        let lines = call["arguments"].as_array().expect("lines");
        let last = lines.last().and_then(Value::as_str).unwrap_or_default();
        assert_eq!(last, format!("({} more values)", 61 - lines.len()));
        assert_eq!(call["client"].as_str().map(str::len), Some(CLIENT_CAP));
    }
}
