use serde_json::{Value, json};

use super::card::{CardOnFile, card_text, parse};
use super::plan_tests::answer;
use super::view::{rows, summary};

fn visa() -> Value {
    json!({ "brand": "visa", "last4": "4242", "exp_month": 4, "exp_year": 2028 })
}

/// The row "Card" of the command and the answer of the tool, for an answer with `card`.
fn shown(card: Option<Value>) -> (Option<String>, Value) {
    let mut answer = answer();
    if let Some(card) = card {
        answer["card"] = card;
    }
    let summary = summary(&super::plan::parse(&answer).expect("the rest of the answer stands"));
    let row = rows(&summary)
        .into_iter()
        .find(|(label, _)| label == "Card")
        .map(|(_, value)| value);
    let tool = serde_json::to_value(summary.for_tool()).expect("serialises");
    (row, tool)
}

#[test]
fn hm_t71_the_command_names_the_card_and_the_tool_says_only_that_one_is_saved() {
    let (row, tool) = shown(Some(visa()));
    assert_eq!(row.as_deref(), Some("Visa ending 4242, expires 04/2028"));
    assert_eq!(tool["cardSaved"], true);
    assert!(tool.get("card").is_none(), "{tool}");
    for part in ["4242", "Visa", "04/2028"] {
        assert!(!tool.to_string().contains(part), "{part} in {tool}");
    }
}

#[test]
fn hm_t71_no_card_is_said_and_no_member_shows_nothing() {
    let (row, tool) = shown(Some(Value::Null));
    assert_eq!(row.as_deref(), Some("No card"));
    assert_eq!(tool["cardSaved"], false);
    let (row, tool) = shown(None);
    assert_eq!((row, tool.get("cardSaved")), (None, None));
}

#[test]
fn hm_t71_a_malformed_card_is_not_known_and_keeps_the_rest_of_the_answer() {
    for wrong in [
        json!("visa"),
        json!({}),
        json!({ "brand": "visa", "last4": "42" }),
        json!({ "brand": "visa", "last4": "4242424242424242" }),
        json!({ "brand": "", "last4": "4242" }),
        json!({ "brand": "visa", "last4": "4242", "exp_month": 13 }),
        json!({ "brand": "visa", "last4": "4242", "exp_year": "2028" }),
    ] {
        let (row, tool) = shown(Some(wrong.clone()));
        assert_eq!((row, tool.get("cardSaved")), (None, None), "{wrong}");
        assert_eq!(tool["amount"], 412);
    }
}

#[test]
fn hm_t71_says_expired_only_after_the_month_of_the_card_ends() {
    let card = parse(&visa()).expect("parses");
    // 2028-04-30 23:59:59 UTC and the second after it.
    assert_eq!(
        card_text(&card, 1_840_751_999),
        "Visa ending 4242, expires 04/2028"
    );
    assert_eq!(
        card_text(&card, 1_840_752_000),
        "Visa ending 4242, expired 04/2028"
    );
    let undated = parse(&json!({ "brand": "amex", "last4": "0005" })).expect("parses");
    assert_eq!(card_text(&undated, 0), "American Express ending 0005");
    assert_eq!(card_text(&CardOnFile::None, 0), "No card");
}
