//! A call of the tools of the lead of a workstream (WKS-014, K10 Section 6.5 E). The hub owns the
//! names of the tools, their schemas and their words, so a call is read only for its shape.
//!
//! Pure. A call holds words of an agent, so it has no `Debug` and cannot go to a log (LOG-007).

use serde_json::{Map, Value, json};

use crate::tree::BadCall;

/// The most bytes of the JSON of one call: the 64 KiB of the request to the hub, less the room of
/// the device and the thread that the daemon adds.
pub const MOST_CALL_BYTES: usize = 64 * 1024 - 256;

/// One call of a lead.
#[derive(Clone, PartialEq, Eq)]
pub enum LeadCall {
    /// The tools that the hub gives this lead now.
    List,
    /// A tool of the hub, with its name and its arguments as the program gave them.
    Tool {
        name: String,
        arguments: Map<String, Value>,
    },
}

impl LeadCall {
    /// The call of the `params` of an MCP `tools/call`.
    ///
    /// # Errors
    /// [`BadCall`] when the name is not text or the arguments are not an object.
    pub fn tool(params: &Value) -> Result<Self, BadCall> {
        let name = params["name"].as_str().filter(|name| !name.is_empty());
        let arguments = match params.get("arguments") {
            None | Some(Value::Null) => Map::new(),
            Some(Value::Object(arguments)) => arguments.clone(),
            Some(_) => return Err(BadCall::Arguments),
        };
        Ok(Self::Tool {
            name: name.ok_or(BadCall::Field("name"))?.to_owned(),
            arguments,
        })
    }

    /// The members of the request to the hub that say what is asked.
    #[must_use]
    pub fn wire(&self) -> Value {
        match self {
            Self::List => json!({ "list": true }),
            Self::Tool { name, arguments } => {
                json!({ "call": { "name": name, "arguments": arguments } })
            }
        }
    }

    /// The call that [`Self::wire`] wrote. A different member, such as a thread, is refused: the
    /// credential of the call says whose it is.
    ///
    /// # Errors
    /// [`BadCall`] as [`Self::tool`], and for a member that a call does not have.
    pub fn from_wire(value: &Value) -> Result<Self, BadCall> {
        let object = value.as_object().filter(|object| object.len() == 1);
        let object = object.ok_or(BadCall::Arguments)?;
        if object.get("list") == Some(&Value::Bool(true)) {
            return Ok(Self::List);
        }
        let call = object.get("call").ok_or(BadCall::Arguments)?;
        let known = |call: &Map<String, Value>| {
            (call.keys()).all(|member| matches!(member.as_str(), "name" | "arguments"))
        };
        if !call.as_object().is_some_and(known) {
            return Err(BadCall::Arguments);
        }
        Self::tool(call)
    }
}

#[cfg(test)]
mod tests {
    use super::{BadCall, LeadCall, MOST_CALL_BYTES};
    use crate::tree::{TOKEN_BYTES, TreeCall, open, seal};
    use proptest::prelude::*;
    use serde_json::json;

    #[test]
    fn wks_014_a_call_reads_back_and_a_call_that_names_a_thread_is_refused() {
        let call = LeadCall::tool(&json!({"name": "any", "arguments": {"thread": "other"}}));
        let call = call.expect("a call of any tool");
        assert!(LeadCall::from_wire(&call.wire()).ok() == Some(call));
        assert!(LeadCall::from_wire(&LeadCall::List.wire()).ok() == Some(LeadCall::List));
        for bad in [
            json!({"list": true, "thread": "x"}),
            json!({"list": false}),
            json!({"list": true, "call": {"name": "x", "arguments": {}}}),
            json!({"call": {"name": "x", "arguments": {}, "thread": "x"}}),
            json!({"call": {"name": 1}}),
            json!({"call": []}),
            json!([]),
        ] {
            assert!(LeadCall::from_wire(&bad).is_err(), "{bad}");
        }
        let wrong = LeadCall::tool(&json!({"name": "x", "arguments": []}));
        assert_eq!(wrong.err(), Some(BadCall::Arguments));
    }

    #[test]
    fn wks_014_a_call_of_a_tree_and_a_call_of_a_lead_never_read_as_the_other() {
        assert!(LeadCall::from_wire(&TreeCall::Children.wire()).is_err());
        assert!(TreeCall::from_wire(&LeadCall::List.wire()).is_err());
        let named = LeadCall::tool(&json!({"name": "anima_thread_children"}));
        assert!(TreeCall::from_wire(&named.expect("a call").wire()).is_err());
    }

    proptest! {
        #[test]
        fn wks_014_any_bytes_read_as_a_call_or_an_error_and_never_panic(bytes in proptest::collection::vec(any::<u8>(), 0..512)) {
            let mut frame = vec![0; TOKEN_BYTES];
            frame.extend_from_slice(&u32::try_from(bytes.len()).expect("short").to_be_bytes());
            frame.extend_from_slice(&bytes);
            if let Ok((_, call)) = open(&frame, MOST_CALL_BYTES) {
                let _ = LeadCall::from_wire(&call);
            }
        }

        #[test]
        fn wks_014_the_words_of_a_call_come_through_unchanged(name in ".{1,40}", text in ".{0,200}") {
            let call = LeadCall::tool(&json!({"name": name, "arguments": {"text": text}})).ok();
            let frame = seal(&[1; TOKEN_BYTES], &call.as_ref().expect("a call").wire(), MOST_CALL_BYTES);
            let (_, read) = open(&frame.expect("a frame"), MOST_CALL_BYTES).expect("reads");
            prop_assert!(LeadCall::from_wire(&read).ok() == call);
        }
    }
}
