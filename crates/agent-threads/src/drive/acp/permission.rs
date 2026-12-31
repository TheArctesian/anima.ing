//! The permission requests of an ACP program and the answers of the person.

use super::AcpAgent;
use crate::drive::request::visible;
use crate::drive::{Answer, DriveError, ProgramRequestId, Request, RequestKind};
use crate::{MAX_OUTPUT, held};
use serde_json::{Value, json};

impl AcpAgent {
    pub(super) fn request(&self, value: &Value) -> Option<Request> {
        let id = ProgramRequestId::from_json(&value["id"])?;
        let params = &value["params"];
        let options = params["options"].as_array()?;
        if options.len() > 32 {
            return None;
        }
        let offered: Vec<Value> = options
            .iter()
            .filter(|option| {
                matches!(
                    option["kind"].as_str(),
                    Some("allow_once" | "allow_always" | "reject_once" | "reject_always")
                ) && option["optionId"]
                    .as_str()
                    .is_some_and(|id| !id.is_empty() && id.len() <= 1024)
            })
            .cloned()
            .collect();
        let ids: std::collections::BTreeSet<_> = offered
            .iter()
            .filter_map(|option| option["optionId"].as_str())
            .collect();
        if offered.len() != options.len() || ids.len() != offered.len() {
            return None;
        }
        let tool = &params["toolCall"];
        let kind = match tool["kind"].as_str() {
            Some("execute") => RequestKind::Command,
            Some("edit" | "delete" | "move") => RequestKind::FileChange,
            _ => RequestKind::Tool,
        };
        let diff = diffs(&tool["content"]);
        let subject = subject(tool);
        // A request that shows the person nothing is not a request that they can allow.
        if subject.is_empty() && diff.is_none() {
            return None;
        }
        // ACP's allow_always has provider-defined persistence, not necessarily session scope.
        // Only allow_once is exposed as Allow; never broaden it to a persistent grant.
        Some(Request {
            id,
            kind,
            tool: visible(&self.tool(&tool["title"])),
            subject,
            diff,
            input: json!({"options":offered}),
            session_rules: Vec::new(),
            offered: Vec::new(),
            questions: Vec::new(),
        })
    }

    /// Answers only an option supplied by this request. Persistent grants are not session grants.
    /// # Errors
    /// Refuses an answer for which the program offered no exact option.
    pub fn answer(&self, request: &Request, answer: &Answer) -> Result<String, DriveError> {
        answer.check(request)?;
        let kind = match answer {
            Answer::Allow => "allow_once",
            Answer::Deny { .. } => "reject_once",
            _ => {
                return Err(DriveError::AnswerDoesNotFit(
                    "the program takes a one-time allow or deny",
                ));
            }
        };
        let mut options = request.input["options"]
            .as_array()
            .into_iter()
            .flatten()
            .filter(|option| option["kind"] == kind);
        let option = options.next();
        // The person never sees the names of the options, so of two they cannot mean one.
        if *answer == Answer::Allow && options.next().is_some() {
            return Err(DriveError::AnswerDoesNotFit(
                "the program offered more than one one-time allow",
            ));
        }
        let option = option.and_then(|option| option["optionId"].as_str());
        let outcome = match (option, answer) {
            (Some(option), _) => json!({"outcome":"selected","optionId":option}),
            (None, Answer::Deny { .. }) => json!({"outcome":"cancelled"}),
            _ => {
                return Err(DriveError::AnswerDoesNotFit(
                    "the program offered no one-time allow",
                ));
            }
        };
        Ok(
            json!({"jsonrpc":"2.0","id":request.id.json(),"result":{"outcome":outcome}})
                .to_string(),
        )
    }
}

/// What the program wants to do, as text. ACP lets a program leave `rawInput` out and say it in
/// the title, in the places or in the text of `content` instead.
fn subject(tool: &Value) -> String {
    let input = &tool["rawInput"];
    let empty = match input {
        Value::Null => true,
        Value::String(text) => text.is_empty(),
        Value::Array(list) => list.is_empty(),
        Value::Object(fields) => fields.is_empty(),
        Value::Bool(_) | Value::Number(_) => false,
    };
    if !empty {
        return visible(&held(&input.to_string(), MAX_OUTPUT));
    }
    let places = rows(&tool["locations"]).filter_map(|place| place["path"].as_str());
    let texts = rows(&tool["content"]).filter_map(|part| part["content"]["text"].as_str());
    let lines: Vec<&str> = tool["title"]
        .as_str()
        .into_iter()
        .chain(places)
        .chain(texts)
        .filter(|line| !line.trim().is_empty())
        .collect();
    visible(&held(&lines.join("\n"), MAX_OUTPUT))
}

/// The changes of files in `content`, as lines of `-` and `+` below the path of each file.
fn diffs(content: &Value) -> Option<String> {
    let mut lines = Vec::new();
    for change in rows(content).filter(|part| part["type"] == "diff") {
        lines.push(change["path"].as_str().unwrap_or_default().to_owned());
        for (mark, text) in [("-", &change["oldText"]), ("+", &change["newText"])] {
            let text = text.as_str().unwrap_or_default();
            lines.extend(text.lines().map(|line| format!("{mark} {line}")));
        }
    }
    (!lines.is_empty()).then(|| visible(&held(&lines.join("\n"), MAX_OUTPUT)))
}

fn rows(list: &Value) -> impl Iterator<Item = &Value> {
    list.as_array().into_iter().flatten()
}
