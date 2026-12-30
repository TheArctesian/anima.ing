//! How a call of the lead reads (WKS-014, WKS-022, RED-001).

use proptest::prelude::*;
use serde_json::{Value, json};

use super::each_call;
use crate::work::workstreams::lead::calls::{BadCall, list, parse};

/// The refused fields of a call of `name`, whose good arguments get `change`.
fn refused(name: &str, change: &Value) -> Vec<&'static str> {
    let calls = each_call(1);
    let mut arguments = calls.into_iter().find(|call| call.0 == name).unwrap().1;
    for (key, value) in change.as_object().unwrap() {
        arguments[key] = value.clone();
    }
    match parse(name, Some(arguments)) {
        Err(BadCall::Fields(fields)) => fields.iter().map(|error| error.field).collect(),
        other => panic!("not a refusal of a field: {other:?}"),
    }
}

#[test]
fn wks_014_the_list_names_each_argument_that_the_hub_reads() {
    let list = list();
    let listed: Vec<(&str, Vec<&String>)> = (list["tools"].as_array().unwrap().iter())
        .map(|tool| {
            let properties = tool["inputSchema"]["properties"].as_object().unwrap();
            (tool["name"].as_str().unwrap(), properties.keys().collect())
        })
        .collect();
    let calls = each_call(1);
    let read: Vec<(&str, Vec<&String>)> = (calls.iter())
        .map(|(name, arguments)| (*name, arguments.as_object().unwrap().keys().collect()))
        .collect();
    assert_eq!(listed, read);
    for call in calls.clone() {
        read_with_required_only(&list, call);
    }
}

/// The call reads with only the arguments that the list says are required, and with no fewer.
fn read_with_required_only(list: &Value, (name, arguments): (&str, Value)) {
    let tools = list["tools"].as_array().unwrap();
    let tool = tools.iter().find(|tool| tool["name"] == name).unwrap();
    let required = tool["inputSchema"]["required"].as_array().unwrap();
    let mut least = arguments;
    let keep = |key: &String, _: &mut Value| required.iter().any(|one| one == key.as_str());
    least.as_object_mut().unwrap().retain(keep);
    assert!(parse(name, Some(least.clone())).is_ok(), "{name}");
    for key in required {
        let mut fewer = least.clone();
        fewer.as_object_mut().unwrap().remove(key.as_str().unwrap());
        let answer = parse(name, Some(fewer));
        assert!(matches!(answer, Err(BadCall::Arguments)), "{name} {key}");
    }
}

#[test]
fn wks_014_a_call_cannot_name_a_workstream_a_level_or_an_unknown_tool() {
    for (name, arguments) in each_call(1) {
        for extra in ["workstream", "level", "byLead", "answer"] {
            let mut more = arguments.clone();
            more[extra] = json!("x");
            let answer = parse(name, Some(more));
            assert!(matches!(answer, Err(BadCall::Arguments)), "{name} {extra}");
        }
        let answer = parse(name, Some(json!([])));
        assert!(matches!(answer, Err(BadCall::Arguments)), "{name}");
    }
    for name in ["anima_workstream_piece_accept", "anima_bot_run", ""] {
        assert!(matches!(parse(name, None), Err(BadCall::Tool)), "{name}");
    }
}

#[test]
fn red_001_a_secret_in_any_text_of_the_lead_is_refused_and_not_repeated() {
    let secret = format!("ghp_{}", "a1B2".repeat(9));
    let texts = [
        ("anima_workstream_piece_propose", "key"),
        ("anima_workstream_piece_propose", "title"),
        ("anima_workstream_piece_propose", "serves"),
        ("anima_workstream_piece_propose", "description"),
        ("anima_workstream_piece_propose", "finishLine"),
        ("anima_workstream_piece_propose_drop", "reason"),
        ("anima_workstream_question_ask", "key"),
        ("anima_workstream_question_ask", "question"),
        ("anima_workstream_question_ask", "recommendation"),
        ("anima_workstream_summary_write", "text"),
    ];
    for (name, field) in texts {
        assert_eq!(refused(name, &json!({ field: secret })), [field], "{name}");
    }
    let options = json!({ "options": ["EUR", secret] });
    assert_eq!(
        refused("anima_workstream_question_ask", &options),
        ["options"]
    );
    let arguments = json!({ "text": secret });
    let error = parse("anima_workstream_summary_write", Some(arguments)).unwrap_err();
    assert!(!format!("{error} {error:?}").contains(&secret));
}

#[test]
fn wks_022_a_question_has_two_to_four_different_answers() {
    let ask = |options: Value| {
        refused(
            "anima_workstream_question_ask",
            &json!({ "options": options }),
        )
    };
    assert_eq!(ask(json!(["A"])), ["options"]);
    assert_eq!(ask(json!(["A", "B", "C", "D", "E"])), ["options"]);
    assert_eq!(ask(json!(["A", "A"])), ["options"]);
    assert_eq!(ask(json!(["A", " "])), ["options"]);
}

proptest! {
    /// LOG-007: whatever a program sends, the hub answers in its own words.
    #[test]
    fn log_007_no_refusal_repeats_a_value_of_any_shape(
        tool in 0_usize..7,
        value in "[a-z]{4}[0-9]{8}",
        shape in 0_usize..6,
        member in 0_usize..7,
    ) {
        let tools = list();
        let name = tools["tools"][tool]["name"].as_str().unwrap_or(&value);
        let known = ["key", "title", "piece", "reason", "options", "text", "question"][member];
        let odd = match shape {
            0 => json!(value),
            1 => json!([value]),
            2 => json!({ value.as_str(): 1 }),
            3 => json!({ known: value }),
            4 => json!({ known: [value, value] }),
            _ => json!({ known: { "a": value } }),
        };
        let words = match parse(name, Some(odd)) {
            Ok(_) => String::new(),
            Err(BadCall::Fields(fields)) => format!("{fields:?}"),
            Err(bad) => bad.to_string(),
        };
        prop_assert!(!words.contains(&value), "{}", words);
    }
}
