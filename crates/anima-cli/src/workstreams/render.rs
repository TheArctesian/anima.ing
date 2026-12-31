//! A workstream, a piece and a decision as records of the terminal. Each document selects its own
//! fields, so a record reads the JSON of the answer and shows the fields that it holds.

use serde::Serialize;
use serde_json::Value;

use crate::output::Table;

fn json<T: Serialize>(value: &T) -> Value {
    serde_json::to_value(value).unwrap_or_default()
}

fn text(value: &Value) -> String {
    match value {
        Value::Null => "-".to_owned(),
        Value::String(text) if text.is_empty() => "-".to_owned(),
        Value::String(text) => text.clone(),
        Value::Array(values) if values.is_empty() => "-".to_owned(),
        Value::Array(values) => values.iter().map(text).collect::<Vec<_>>().join(", "),
        other => other.to_string(),
    }
}

/// `WAITS_FOR_YOU (MERGE)`, `PROPOSED (by the lead)` or the state alone.
fn state(piece: &Value) -> String {
    let state = text(&piece["state"]);
    match &piece["wait"] {
        Value::String(wait) => format!("{state} ({wait})"),
        _ if state == "PROPOSED" && piece["createdByLead"] == true => {
            format!("{state} (by the lead)")
        }
        _ => state,
    }
}

/// What the person reads before the word on a piece. `serves` is text of the lead.
const OUTLINE: [(&str, &str); 3] = [
    ("Description", "description"),
    ("Finish line", "finishLine"),
    ("The lead says it serves", "serves"),
];

fn rows(value: &Value) -> impl Iterator<Item = &Value> {
    value.as_array().into_iter().flatten()
}

/// `<repository> <branch> (SQUASH)`, one for each branch.
fn merges(merges: &Value) -> String {
    let shown: Vec<String> = rows(merges)
        .map(|merge| {
            let own = match merge["ownProcedure"] {
                Value::Bool(true) => ", own procedure",
                _ => "",
            };
            let [repository, branch, method] =
                ["repositoryId", "branch", "method"].map(|key| text(&merge[key]));
            format!("{repository} {branch} ({method}{own})")
        })
        .collect();
    if shown.is_empty() {
        "-".to_owned()
    } else {
        shown.join(", ")
    }
}

/// The labels of the fields that a record shows when the document selects them.
const FIELDS: [(&str, &str); 6] = [
    ("Projects", "projectIds"),
    ("Lead", "leadBotId"),
    ("At one time", "atOnce"),
    ("Review", "review"),
    ("Merges its own checks", "mergesOwnChecks"),
    ("Reads everyone", "readsEveryone"),
];

const BRIEF: [(&str, &str); 4] = [
    ("Purpose", "purpose"),
    ("Not part of it", "notPartOfIt"),
    ("Finished when", "finishedWhen"),
    ("Open questions", "openQuestions"),
];

/// The record of one workstream.
pub fn stream<T: Serialize>(stream: &T) -> Table {
    let stream = json(stream);
    let mut table = Table::record();
    table.pair("Name", text(&stream["name"]));
    table.pair("ID", text(&stream["id"]));
    table.pair("State", text(&stream["state"]));
    table.pair("Level", text(&stream["level"]));
    table.pair("Revision", text(&stream["revision"]));
    for (label, key) in FIELDS {
        if let Some(value) = stream.get(key) {
            table.pair(label, text(value));
        }
    }
    table.pair("Merges into", merges(&stream["merges"]));
    if let Some(brief) = stream.get("brief") {
        for (label, key) in BRIEF {
            table.pair(label, text(&brief[key]));
        }
    }
    if stream["summary"].is_string() {
        table.pair("Summary of the lead", text(&stream["summary"]));
        table.pair("Summary written", text(&stream["summaryAt"]));
    }
    for piece in rows(&stream["pieces"]) {
        let [id, title] = ["id", "title"].map(|key| text(&piece[key]));
        table.pair("Piece", format!("{}  {title}  {id}", state(piece)));
        if piece["state"] == "PROPOSED" {
            for (label, key) in OUTLINE {
                table.pair(label, text(&piece[key]));
            }
        }
        if piece["dropProposed"].is_string() {
            table.pair("The lead proposes to drop it", text(&piece["dropProposed"]));
        }
    }
    for decision in rows(&stream["decisions"]) {
        let [id, question, answer] = ["id", "question", "answer"].map(|key| text(&decision[key]));
        let (label, answer) = if decision["answer"].is_null() {
            ("The lead asks", text(&decision["options"]))
        } else {
            ("Decision", answer)
        };
        table.pair(label, format!("{question}  {answer}  {id}"));
        if decision["answer"].is_null() && decision["recommendation"].is_string() {
            table.pair("The lead recommends", text(&decision["recommendation"]));
        }
    }
    table
}

/// The list of workstreams, one to a row, with what waits for the person.
pub fn streams<T: Serialize>(streams: &[T]) -> Table {
    let mut table = Table::new(vec![
        "NAME",
        "STATE",
        "LEVEL",
        "PIECES",
        "WAIT FOR YOU",
        "ID",
    ]);
    for stream in streams {
        let stream = json(stream);
        let pieces = rows(&stream["pieces"]).count();
        let waiting = rows(&stream["pieces"]).filter(|piece| piece["state"] == "WAITS_FOR_YOU");
        let open = rows(&stream["decisions"]).filter(|decision| decision["answer"].is_null());
        table.row(vec![
            text(&stream["name"]).into(),
            text(&stream["state"]).into(),
            text(&stream["level"]).into(),
            pieces.to_string().into(),
            (waiting.count() + open.count()).to_string().into(),
            text(&stream["id"]).into(),
        ]);
    }
    table
}

/// The record of one piece.
pub fn piece<T: Serialize>(piece: &T) -> Table {
    let piece = json(piece);
    let mut table = Table::record();
    table.pair("Title", text(&piece["title"]));
    table.pair("ID", text(&piece["id"]));
    table.pair("State", state(&piece));
    let lead = piece["createdByLead"] == true;
    table.pair("Made by", if lead { "the lead" } else { "you" });
    for (label, key) in OUTLINE {
        if key != "serves" || lead {
            table.pair(label, text(&piece[key]));
        }
    }
    for (label, key) in [
        ("Notes", "notes"),
        ("Waits for", "waitsFor"),
        ("Repository", "repositoryId"),
        ("Threads", "threadIds"),
        ("Pull request", "pullRequestNumber"),
        ("Issue", "issueNumber"),
        ("Merged", "mergedSha"),
    ] {
        table.pair(label, text(&piece[key]));
    }
    table
}

/// The pieces of a workstream in the order of the work.
pub fn pieces<T: Serialize>(stream: &T) -> Table {
    let mut table = Table::new(vec!["TITLE", "STATE", "NOTES", "ID"]);
    for piece in rows(&json(stream)["pieces"]) {
        table.row(vec![
            text(&piece["title"]).into(),
            state(piece).into(),
            text(&piece["notes"]).into(),
            text(&piece["id"]).into(),
        ]);
    }
    table
}

/// The record of one decision.
pub fn decision<T: Serialize>(decision: &T) -> Table {
    let decision = json(decision);
    let mut table = Table::record();
    for (label, key) in [
        ("The lead asked", "question"),
        ("ID", "id"),
        ("Answer", "answer"),
        ("Reason", "reason"),
        ("Pieces", "pieceIds"),
        ("Revision", "revision"),
    ] {
        table.pair(label, text(&decision[key]));
    }
    table
}
