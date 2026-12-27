//! The open question of a thread, read from the `asked` entry that the device uploaded (TH185).
//!
//! The entry comes from a device: each field is checked and capped here, and a value that does
//! not fit gives no question, or a question with no choices, never an error.

use serde_json::Value;
use uuid::Uuid;

use super::super::model::Question;

/// The most characters of the text of a question; a longer text is cut and ends with "…".
const MOST_TEXT: usize = 500;
/// The most choices that a row shows as buttons.
const MOST_CHOICES: usize = 8;
/// The most characters of one choice; a longer choice is not cut, it removes all the choices.
const MOST_CHOICE: usize = 120;

/// The question of an `asked` entry, or `None` when the entry is not a question of the agent.
///
/// The choices are empty when one tap cannot answer the request: it holds more than one
/// question, its question takes more than one choice, or its choices do not fit a row.
pub(super) fn open(asked: &Value) -> Option<Question> {
    if asked.get("change")?.as_str()? != "asked" {
        return None;
    }
    let request = Uuid::parse_str(asked.get("request")?.as_str()?).ok()?;
    let detail = asked.get("detail")?;
    if detail.get("kind")?.as_str()? != "question" {
        return None;
    }
    let questions = detail.get("questions")?.as_array()?;
    let first = questions.first()?;
    let text = capped(&one_line(first.get("text")?.as_str()?))?;
    let single = questions.len() == 1 && first.get("many").and_then(Value::as_bool) != Some(true);
    let choices = if single {
        first
            .get("choices")
            .and_then(choices_of)
            .unwrap_or_default()
    } else {
        Vec::new()
    };
    Some(Question {
        request,
        text,
        choices,
    })
}

/// The choices as labels, or `None` when one of them does not fit: each a string of text, at most
/// [`MOST_CHOICE`] characters, no two the same.
fn choices_of(value: &Value) -> Option<Vec<String>> {
    let values = value.as_array()?;
    if values.len() > MOST_CHOICES {
        return None;
    }
    let mut labels: Vec<String> = Vec::with_capacity(values.len());
    for value in values {
        let label = one_line(value.as_str()?);
        if label.is_empty() || label.chars().count() > MOST_CHOICE || labels.contains(&label) {
            return None;
        }
        labels.push(label);
    }
    Some(labels)
}

/// The text with each control character as a space, trimmed.
fn one_line(text: &str) -> String {
    text.chars()
        .map(|ch| if ch.is_control() { ' ' } else { ch })
        .collect::<String>()
        .trim()
        .to_owned()
}

/// The text cut to [`MOST_TEXT`] characters, or `None` when it is empty.
fn capped(text: &str) -> Option<String> {
    if text.is_empty() {
        return None;
    }
    if text.chars().count() <= MOST_TEXT {
        return Some(text.to_owned());
    }
    let mut cut: String = text.chars().take(MOST_TEXT - 1).collect();
    cut.push('…');
    Some(cut)
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;
    use serde_json::json;

    use super::*;

    const REQUEST: &str = "6d1c3f0e-8a42-4b6e-9a43-2d0f6c1b7e55";

    fn asked(questions: &Value) -> Value {
        json!({
            "change": "asked",
            "request": REQUEST,
            "detail": { "kind": "question", "tool": "AskUserQuestion", "subject": "",
                        "session_rules": [], "questions": questions },
        })
    }

    fn question(text: &str, choices: &[&str], many: bool) -> Value {
        json!({ "key": text, "header": null, "text": text, "choices": choices, "many": many })
    }

    #[test]
    fn th185_a_single_question_gives_its_text_and_each_choice() {
        let found = open(&asked(&json!([question(
            "Push fix/812-login?",
            &["Push only", "Push and mark ready"],
            false
        )])))
        .expect("a question");
        assert_eq!(found.request.to_string(), REQUEST);
        assert_eq!(found.text, "Push fix/812-login?");
        assert_eq!(found.choices, ["Push only", "Push and mark ready"]);
    }

    #[test]
    fn th185_a_request_that_one_tap_cannot_answer_gives_the_text_and_no_choices() {
        let many = open(&asked(&json!([question("Which?", &["a", "b"], true)]))).unwrap();
        assert_eq!(many.choices, Vec::<String>::new());
        let two = open(&asked(&json!([
            question("First?", &["a"], false),
            question("Second?", &["b"], false)
        ])))
        .unwrap();
        assert_eq!(two.text, "First?");
        assert_eq!(two.choices, Vec::<String>::new());
        let same = open(&asked(&json!([question("Which?", &["a", "a"], false)]))).unwrap();
        assert_eq!(same.choices, Vec::<String>::new());
        let long = "x".repeat(MOST_CHOICE + 1);
        let wide = open(&asked(&json!([question("Which?", &[&long], false)]))).unwrap();
        assert_eq!(wide.choices, Vec::<String>::new());
    }

    #[test]
    fn th185_an_approval_or_a_different_change_is_not_a_question() {
        let mut approval = asked(&json!([]));
        approval["detail"]["kind"] = json!("command");
        assert_eq!(open(&approval), None);
        let mut closed = asked(&json!([question("Which?", &["a"], false)]));
        closed["change"] = json!("closed");
        assert_eq!(open(&closed), None);
        let mut bad_id = asked(&json!([question("Which?", &["a"], false)]));
        bad_id["request"] = json!("not-a-uuid");
        assert_eq!(open(&bad_id), None);
        assert_eq!(open(&asked(&json!([question("   ", &["a"], false)]))), None);
    }

    #[test]
    fn th185_text_from_the_device_loses_its_control_characters_and_is_capped() {
        let hostile = format!("Push?\u{1b}[31m\nnow{}", "y".repeat(MOST_TEXT));
        let found = open(&asked(&json!([question(&hostile, &["Yes\u{7}"], false)]))).unwrap();
        assert!(!found.text.chars().any(char::is_control));
        assert_eq!(found.text.chars().count(), MOST_TEXT);
        assert!(found.text.ends_with('…'));
        assert_eq!(found.choices, ["Yes"]);
    }

    fn json_value() -> impl Strategy<Value = Value> {
        let leaf = prop_oneof![
            Just(Value::Null),
            any::<bool>().prop_map(Value::Bool),
            any::<i64>().prop_map(Value::from),
            ".{0,40}".prop_map(Value::String),
            Just(Value::String(REQUEST.to_owned())),
            Just(Value::String("asked".to_owned())),
            Just(Value::String("question".to_owned())),
        ];
        leaf.prop_recursive(4, 64, 8, |inner| {
            prop_oneof![
                prop::collection::vec(inner.clone(), 0..10).prop_map(Value::Array),
                prop::collection::btree_map(
                    prop_oneof![
                        Just("change".to_owned()),
                        Just("request".to_owned()),
                        Just("detail".to_owned()),
                        Just("kind".to_owned()),
                        Just("questions".to_owned()),
                        Just("text".to_owned()),
                        Just("choices".to_owned()),
                        Just("many".to_owned()),
                        "[a-z]{1,6}",
                    ],
                    inner,
                    0..6
                )
                .prop_map(|map| Value::Object(map.into_iter().collect())),
            ]
        })
    }

    proptest! {
        #[test]
        fn th185_any_entry_gives_a_bounded_question_or_none(value in json_value()) {
            if let Some(found) = open(&value) {
                prop_assert!(!found.text.is_empty());
                prop_assert!(found.text.chars().count() <= MOST_TEXT);
                prop_assert!(!found.text.chars().any(char::is_control));
                prop_assert!(found.choices.len() <= MOST_CHOICES);
                for label in &found.choices {
                    prop_assert!(!label.is_empty() && label.chars().count() <= MOST_CHOICE);
                    prop_assert!(!label.chars().any(char::is_control));
                }
            }
        }
    }
}
