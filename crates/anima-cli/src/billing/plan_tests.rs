use serde_json::{Value, json};

use super::money::{Money, amount_text};
use super::plan::{
    ESTIMATE_NOTE, NOT_CHARGED, PAID_BY_ANOTHER, billing_text, hours_text, parse, price_text,
};

/// The example of `contracts/account-usage.md`, with a sample price that is not one of
/// Anima.ing (R-434).
pub(super) fn answer() -> Value {
    json!({
        "version": 1, "account": "cus_test", "period": "2026-11", "until": 1_795_161_600_u64,
        "currency": "usd", "total": 412, "prices_set": true,
        "lines": [
            { "kind": "running", "seconds": 40_000, "amount": 300 },
            { "kind": "running", "seconds": 5_000, "amount": 112 },
            { "kind": "asleep", "seconds": 1_800, "amount": 0 },
        ],
        "hubs": [{ "id": "h1", "plan": "hobby", "paid_by_another": false,
                   "month_price": { "running": 700, "asleep": 700 } }],
    })
}

fn usd(minor: u64) -> Money {
    Money {
        minor,
        currency: "USD".to_owned(),
    }
}

fn with_hub(change: &Value) -> Value {
    let mut answer = answer();
    for (key, value) in change.as_object().expect("an object") {
        answer["hubs"][0][key] = value.clone();
    }
    answer
}

#[test]
fn hm_t68_the_plan_has_the_price_from_the_pool_the_hours_and_the_amount_so_far() {
    let plan = parse(&answer()).expect("the example parses");
    assert_eq!(plan.hubs[0].plan, "Hobby");
    assert_eq!(plan.hubs[0].month_price, Some((usd(700), usd(700))));
    assert_eq!((plan.awake_seconds, plan.asleep_seconds), (45_000, 1_800));
    assert_eq!(plan.amount, Some(usd(412)));
    assert_eq!(price_text(&(usd(700), usd(700))), "$7 a month, plus tax");
    assert_eq!(
        price_text(&(usd(700), usd(150))),
        "$7 a month awake, $1.50 asleep, plus tax"
    );
    assert_eq!(amount_text(&usd(412)), "$4.12");
    assert_eq!([hours_text(1_800), hours_text(45_000)], ["0.5 h", "12 h"]);
    assert!(ESTIMATE_NOTE.starts_with("So far this month, before tax."));
}

#[test]
fn hm_d43_a_free_plan_no_prices_or_a_pool_before_the_price_give_no_price_and_the_rest_stands() {
    let free = parse(&with_hub(&json!({ "plan": "free" }))).expect("parses");
    assert_eq!(
        (free.hubs[0].month_price.clone(), free.amount),
        (None, None)
    );
    let mut unpriced = answer();
    unpriced["prices_set"] = json!(false);
    assert_eq!(parse(&unpriced).expect("parses").hubs[0].month_price, None);
    for old in [json!(null), json!({ "running": 700 }), json!("cheap")] {
        let plan = parse(&with_hub(&json!({ "month_price": old }))).expect("parses");
        assert_eq!(
            (plan.hubs[0].month_price.clone(), plan.amount),
            (None, Some(usd(412)))
        );
    }
}

#[test]
fn hm_t68_says_how_and_when_the_account_is_billed() {
    let words = |answer: &Value| billing_text(&parse(answer).expect("parses"));
    assert_eq!(
        words(&answer()),
        "Billed once a month. The invoice for November 2026 comes at the start of December 2026."
    );
    let mut december = answer();
    december["period"] = json!("2026-12");
    assert_eq!(
        words(&december),
        "Billed once a month. The invoice for December 2026 comes at the start of January 2027."
    );
    assert_eq!(words(&with_hub(&json!({ "plan": "free" }))), NOT_CHARGED);
    assert_eq!(
        words(&with_hub(&json!({ "paid_by_another": true }))),
        PAID_BY_ANOTHER
    );
}

#[test]
fn hm_t68_an_answer_with_a_used_member_missing_or_of_another_kind_is_no_plan() {
    let mut wrong = Vec::new();
    for (key, value) in [
        ("period", json!("11/2026")),
        ("period", json!("2026-13")),
        ("currency", json!("dollars")),
        ("total", json!(1.5)),
        ("prices_set", json!("yes")),
        ("lines", json!([{ "kind": "on", "seconds": 1 }])),
        ("hubs", json!([{ "id": "h1", "plan": "" }])),
    ] {
        let mut answer = answer();
        answer[key] = value;
        wrong.push(answer);
    }
    wrong.push(json!(null));
    for answer in wrong {
        assert!(parse(&answer).is_none(), "{answer}");
    }
}

#[test]
fn r_906_a_further_hub_says_it_draws_on_the_monthly_usage_in_the_place_of_a_price() {
    let mut two = answer();
    let mut further = two["hubs"][0].clone();
    further["id"] = json!("h2");
    further["included"] = json!(false);
    two["hubs"].as_array_mut().expect("a list").push(further);
    let summary = super::view::summary(&parse(&two).expect("parses"));
    let prices: Vec<_> = summary
        .hubs
        .iter()
        .map(|hub| (hub.further, hub.price.as_str()))
        .collect();
    assert_eq!(
        prices,
        [
            (false, "$7 a month, plus tax"),
            (true, super::plan::FURTHER_HUB)
        ]
    );
}
