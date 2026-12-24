//! The MCP tool call behind a request, for the audit log (MCP-026). `anima mcp` says it for a
//! destructive call that ran without a question; like the agent declaration (LOG-016), it is a
//! claim of the client: it grants nothing, and one that cannot be read is no claim and no error.

use axum::http::HeaderMap;
use base64::{Engine as _, engine::general_purpose::URL_SAFE_NO_PAD};
use serde::Deserialize;
use serde_json::{Map, Value, json};

/// The header of the call on `POST /graphql` (K7, MCP-026).
pub const TOOL_CALL_HEADER: &str = "anima-tool-call";

/// The field of `AuditEntry.change` that holds the call.
const FIELD: &str = "mcpCall";

const MAX_HEADER: usize = 8 * 1024;
const MAX_NAME: usize = 100;
/// 40 arguments, as the approval question shows (MCP-013), and the line that counts the rest.
const MAX_ARGUMENTS: usize = 41;
const MAX_ARGUMENT: usize = 400;

/// One tool call, as its client described it.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct ToolCall {
    /// `anima_<noun>_<verb>` (MCP-011).
    tool: String,
    /// The name that the MCP client gave at `initialize`.
    client: String,
    /// One `path: value` line for each argument, cleaned and cut as in MCP-013.
    #[serde(default)]
    arguments: Vec<String>,
}

impl ToolCall {
    /// The call that `headers` describe: exactly one header with base64url JSON that names an
    /// Anima.ing tool. Texts are cut to their limits and lose their control characters.
    #[must_use]
    pub fn of_headers(headers: &HeaderMap) -> Option<Self> {
        let mut values = headers.get_all(TOOL_CALL_HEADER).iter();
        let (Some(value), None) = (values.next(), values.next()) else {
            return None;
        };
        if value.len() > MAX_HEADER {
            return None;
        }
        let text = URL_SAFE_NO_PAD.decode(value.as_bytes()).ok()?;
        let call: Self = serde_json::from_slice(&text).ok()?;
        is_tool(&call.tool).then(|| Self {
            tool: call.tool,
            client: plain(&call.client, MAX_NAME),
            arguments: (call.arguments.iter().take(MAX_ARGUMENTS))
                .map(|line| plain(line, MAX_ARGUMENT))
                .collect(),
        })
    }

    /// `change` with this call beside its fields. The caller redacts the result (LOG-007).
    pub(super) fn beside(&self, change: Value) -> Value {
        let mut fields = match change {
            Value::Object(fields) => fields,
            Value::Null => Map::new(),
            other => Map::from_iter([("change".to_owned(), other)]),
        };
        let call = json!({ "tool": self.tool, "client": self.client, "arguments": self.arguments });
        fields.insert(FIELD.to_owned(), call);
        Value::Object(fields)
    }
}

fn is_tool(name: &str) -> bool {
    name.len() <= MAX_NAME
        && name.strip_prefix("anima_").is_some_and(|rest| {
            !rest.is_empty()
                && (rest.bytes()).all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_')
        })
}

fn plain(text: &str, limit: usize) -> String {
    text.chars()
        .filter(|c| !c.is_control())
        .take(limit)
        .collect()
}

#[cfg(test)]
mod tests {
    use axum::http::HeaderValue;

    use super::*;

    fn headers(values: &[&str]) -> HeaderMap {
        let mut headers = HeaderMap::new();
        for value in values {
            let value = HeaderValue::from_str(value).expect("a header value");
            headers.append(TOOL_CALL_HEADER, value);
        }
        headers
    }

    fn encoded(call: &Value) -> String {
        URL_SAFE_NO_PAD.encode(call.to_string())
    }

    #[test]
    fn mcp_026_the_call_stands_beside_the_change_with_its_texts_cut() {
        let long = "é".repeat(500);
        let call = json!({ "tool": "anima_check_delete", "client": "claude\u{7}-code",
                           "arguments": ["check: \"HTTPS\"", long] });
        let call = ToolCall::of_headers(&headers(&[&encoded(&call)])).expect("a call");
        let change = call.beside(json!({ "name": "HTTPS" }));
        assert_eq!(change["name"], "HTTPS");
        assert_eq!(change[FIELD]["tool"], "anima_check_delete");
        assert_eq!(change[FIELD]["client"], "claude-code");
        assert_eq!(change[FIELD]["arguments"][0], "check: \"HTTPS\"");
        let cut = change[FIELD]["arguments"][1].as_str().unwrap_or_default();
        assert_eq!(cut.chars().count(), MAX_ARGUMENT);
        assert_eq!(call.beside(json!(["a"]))["change"], json!(["a"]));
    }

    #[test]
    fn mcp_026_a_header_that_is_not_one_readable_call_says_nothing() {
        let good = encoded(&json!({ "tool": "anima_check_delete", "client": "it" }));
        assert!(ToolCall::of_headers(&headers(&[&good])).is_some());
        let other = encoded(&json!({ "tool": "rm -rf", "client": "it" }));
        let large = "A".repeat(MAX_HEADER + 1);
        for values in [
            &[][..] as &[&str],
            &[&good, &good],
            &["not base64!"],
            &["bm90IGpzb24"],
            &[&other],
            &[&large],
        ] {
            assert_eq!(ToolCall::of_headers(&headers(values)), None, "{values:?}");
        }
    }
}
