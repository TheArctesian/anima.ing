//! Our sentences for what a check found. The codes stay beside them.
use crate::linux::owner::member_or_null;
use serde_json::{Map, Value};

/// Gives the check of a job its `words`: a sentence for each code in `left` and `warnings`.
pub fn explain(check: &mut Value) {
    if !check.is_object() {
        return;
    }
    member_or_null(check, "warnings");
    let left = check["left"].as_array().into_iter().flatten();
    let warnings = check["warnings"].as_array().into_iter().flatten();
    let words: Map<_, _> = left
        .chain(warnings)
        .map(|item| &item["code"])
        .filter_map(Value::as_str)
        .map(|code| (code.to_owned(), Value::from(sentence(code))))
        .collect();
    check["words"] = Value::Object(words);
}

fn sentence(code: &str) -> &'static str {
    match code {
        "link" => "It is a link to another place.",
        "special" => "It is not an ordinary file.",
        "bad_path" => "Its name or its place cannot be used here.",
        "name_taken" => "Something in the folder already has this name.",
        "no_access" => "The old drive or server does not let this server read it.",
        "other_drive" => "It is on another drive.",
        "system" => "The old computer keeps it for itself.",
        "unreadable" => "The old drive or server could not read it.",
        "changing" => "It changed again and again while it was read.",
        "not_found" => "It is not there any more.",
        "not_closed_well" => {
            "This drive was not removed safely the last time. Its newest changes may be missing."
        }
        "part_not_found" => "A part that you left out is not there any more.",
        _ => "The reason is not known.",
    }
}
