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
        let mut offered: Vec<Value> = options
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
        let mut said = said(tool);
        // What the person cannot judge they can only deny: the allow is not kept, and the
        // request says why.
        let why = unclear(tool, &said, &offered);
        // The kinds of Anima have no word for these two, and a title need not name them.
        if let Some(act @ ("delete" | "move")) = tool["kind"].as_str() {
            said.insert(0, format!("{} wants to {act}:", self.name));
        }
        if let Some(why) = why {
            offered.retain(|option| option["kind"] != "allow_once");
            // First, so that a long text never cuts it off.
            said.insert(
                0,
                format!("{} {why}, so it can only be denied here.", self.name),
            );
        }
        // ACP's allow_always has provider-defined persistence, not necessarily session scope.
        // Only allow_once is exposed as Allow; never broaden it to a persistent grant.
        Some(Request {
            id,
            kind,
            // A title can be the words of the model, so the name of the tool comes first.
            tool: visible(&self.tool(if tool["name"].is_string() {
                &tool["name"]
            } else {
                &tool["title"]
            })),
            subject: held(&said.join("\n"), MAX_OUTPUT),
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
        let option = request.input["options"]
            .as_array()
            .into_iter()
            .flatten()
            .find(|option| option["kind"] == kind)
            .and_then(|option| option["optionId"].as_str());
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

/// What the program said of what it wants to do: the input, the title, the places and the text.
/// ACP lets a program leave out each of them, so the person reads all that came. The input is
/// first: it holds the command, and a view of one line cuts the end off.
fn said(tool: &Value) -> Vec<String> {
    let input = &tool["rawInput"];
    let input = says_something(input).then(|| input.to_string());
    let places = rows(&tool["locations"]).filter_map(|place| place["path"].as_str());
    let texts = rows(&tool["content"]).filter_map(|part| part["content"]["text"].as_str());
    input
        .as_deref()
        .into_iter()
        .chain(tool["title"].as_str())
        .chain(places)
        .chain(texts)
        .map(visible)
        .filter(|line| !line.trim().is_empty())
        .collect()
}

/// Whether a value holds a word that shows, a number or a yes or no at any depth.
fn says_something(value: &Value) -> bool {
    match value {
        Value::Null => false,
        Value::String(text) => !visible(text).trim().is_empty(),
        Value::Array(list) => list.iter().any(says_something),
        Value::Object(fields) => fields.values().any(says_something),
        Value::Bool(_) | Value::Number(_) => true,
    }
}

/// Why the person cannot judge the request, for the end of a sentence about the program.
fn unclear(tool: &Value, said: &[String], offered: &[Value]) -> Option<&'static str> {
    let mut changes = rows(&tool["content"]).filter(|part| part["type"] == "diff");
    let allows = offered
        .iter()
        .filter(|option| option["kind"] == "allow_once");
    if changes.any(|change| path(change).is_none()) {
        Some("did not say which file it wants to change")
    } else if said.is_empty() && diffs(&tool["content"]).is_none() {
        Some("did not say what it wants to do")
    } else if allows.count() > 1 {
        Some("offers more than one kind of permission for this")
    } else {
        None
    }
}

/// The changes of files in `content`, as lines of `-` and `+` below the path of each file.
fn diffs(content: &Value) -> Option<String> {
    let mut lines = Vec::new();
    for change in rows(content).filter(|part| part["type"] == "diff") {
        let Some(path) = path(change) else {
            continue;
        };
        lines.push(path);
        for (mark, text) in [("-", &change["oldText"]), ("+", &change["newText"])] {
            let text = text.as_str().unwrap_or_default();
            lines.extend(text.lines().map(|line| format!("{mark} {line}")));
        }
    }
    (!lines.is_empty()).then(|| visible(&held(&lines.join("\n"), MAX_OUTPUT)))
}

fn path(change: &Value) -> Option<String> {
    let path = visible(change["path"].as_str()?);
    (!path.trim().is_empty()).then_some(path)
}

fn rows(list: &Value) -> impl Iterator<Item = &Value> {
    list.as_array().into_iter().flatten()
}
