use serde_json::{Value, json};

use super::money::Money;
use super::monthly::{parse, summary};
use super::plan;
use super::plan_tests::answer;
use super::view;

const OFF: &str = "Extra use costs more than your monthly usage. It goes on your monthly invoice, with your plan. Your hub keeps running either way.";
const OPEN: &str = "Your hub is included in your plan. Your monthly usage is for what you turn on, such as compute, and starts again on 1 December.";
const PAUSED: &str =
    "Just-in-time use, such as compute, is paused until 1 December. Your hub keeps running.";
const NO_BUDGET: &str =
    "Your plan includes your hub, and no monthly usage for compute, VPN exits or AI inference.";

/// The `budget` of the example of `contracts/account-usage.md`, with `change` over it; a sample
/// cap, not one of Anima.ing. `starts_again` is 2026-12-01 00:00 UTC.
fn budget(change: &Value) -> Value {
    let mut budget = json!({
        "version": 1, "period": "2026-11", "starts_again": 1_796_083_200_u64, "costs_set": true,
        "state": "open", "used_percent": 42, "warning": null,
        "parts": [{ "part": "compute", "always_on": false, "percent": 42 }],
        "extra": { "on": true, "cap": 2000, "used": 0, "currency": "usd" },
    });
    for (key, value) in change.as_object().expect("an object") {
        budget[key] = value.clone();
    }
    budget
}

fn with_budget(budget: Value) -> plan::Plan {
    let mut answer = answer();
    answer["budget"] = budget;
    plan::parse(&answer).expect("the rest of the answer stands")
}

/// The value and the hint of "Monthly usage", then of "Extra use" when it is shown.
fn words(change: &Value) -> Vec<String> {
    let usage = summary(&parse(&budget(change)));
    let mut words = vec![usage.used, usage.note.unwrap_or_default()];
    if let Some(extra) = usage.extra {
        words.extend([extra.words, extra.note]);
    }
    words
}

#[test]
fn hm_t69_each_state_has_the_words_of_settings_with_the_day_in_utc_and_the_amounts_as_so_far() {
    let on = "On, up to $20.00 a month";
    let off = json!({ "on": false, "cap": 0, "used": 0, "currency": "usd" });
    assert_eq!(
        words(&json!({})),
        [
            "42% used",
            OPEN,
            on,
            "This month so far: $0.00. It goes on your monthly invoice, with your plan."
        ]
    );
    assert_eq!(words(&json!({ "used_percent": 0 }))[0], "Less than 1% used");
    assert_eq!(
        words(&json!({ "used_percent": 85, "warning": 80, "extra": off })),
        [
            "85% used",
            "At 100%, just-in-time use, such as compute, pauses until 1 December, unless extra use is on. Your hub keeps running.",
            "Off",
            OFF,
        ]
    );
    assert_eq!(
        words(&json!({ "used_percent": 100, "warning": 100 }))[0],
        "All used"
    );
    let extra = json!({ "on": true, "cap": 2000, "used": 450, "currency": "USD" });
    assert_eq!(
        words(&json!({ "state": "extra", "used_percent": 112, "warning": 100, "extra": extra })),
        [
            "All used",
            "Your monthly usage is used up. Extra use is on: $4.50 so far this month, up to $20.00.",
            on,
            "This month so far: $4.50. It goes on your monthly invoice, with your plan."
        ]
    );
    let capped = json!({ "on": true, "cap": 2000, "used": 2000, "currency": "usd" });
    assert_eq!(
        words(&json!({ "state": "paused", "used_percent": 130, "warning": 100, "extra": capped }))
            [..2],
        [
            "All used".to_owned(),
            format!(
                "{PAUSED} You have reached your cap of extra use, $20.00. To go on now, raise the cap in your account."
            )
        ]
    );
    assert_eq!(
        words(&json!({ "state": "paused", "used_percent": 100, "warning": 100, "extra": off })),
        [
            "All used".to_owned(),
            format!("{PAUSED} To go on now, turn on extra use in your account."),
            "Off".to_owned(),
            OFF.to_owned()
        ]
    );
}

#[test]
fn hm_t69_a_plan_with_no_monthly_usage_has_no_extra_use_and_reads_no_percentage() {
    for change in [
        json!({ "state": "no_budget" }),
        json!({ "state": "no_budget", "used_percent": "none", "extra": null }),
    ] {
        assert_eq!(words(&change), ["None", NO_BUDGET]);
    }
}

#[test]
fn hm_t69_no_budget_shows_nothing_new_and_a_bad_one_is_not_available_while_the_rest_stands() {
    let mut absent = answer();
    absent.as_object_mut().expect("an object").remove("budget");
    assert_eq!(plan::parse(&absent).expect("parses").monthly, None);
    let bad_extra = |key: &str, value: Value| {
        let mut extra = json!({ "on": true, "cap": 2000, "used": 0, "currency": "usd" });
        extra[key] = value;
        budget(&json!({ "extra": extra }))
    };
    for bad in [
        json!(null),
        json!("on"),
        budget(&json!({ "costs_set": false })),
        budget(&json!({ "costs_set": null })),
        budget(&json!({ "state": "closed" })),
        budget(&json!({ "used_percent": -1 })),
        budget(&json!({ "used_percent": 4.5 })),
        budget(&json!({ "warning": 50 })),
        budget(&json!({ "starts_again": "2026-12-01" })),
        budget(&json!({ "extra": null })),
        bad_extra("on", json!("yes")),
        bad_extra("currency", json!("dollars")),
    ] {
        let plan = with_budget(bad.clone());
        let usage = summary(plan.monthly.as_ref().expect("a budget is given"));
        assert_eq!(
            (usage.used.as_str(), usage.note, usage.extra.is_none()),
            ("Not available just now", None, true),
            "{bad}"
        );
        let usd = Money {
            minor: 412,
            currency: "USD".to_owned(),
        };
        assert_eq!(plan.amount, Some(usd), "{bad}");
    }
}

#[test]
fn hm_t69_anima_billing_gives_the_two_rows_after_the_month_so_far_as_two_sentences() {
    let rows = view::rows(&view::summary(&with_budget(budget(&json!({})))));
    let labels: Vec<&str> = rows.iter().map(|(label, _)| label.as_str()).collect();
    let at = |label| labels.iter().position(|one| *one == label);
    assert!(
        at("Estimate") < at("Monthly usage") && at("Extra use") < at("Billing"),
        "{labels:?}"
    );
    assert_eq!(at("Monthly usage").map(|place| place + 1), at("Used by"));
    assert_eq!(at("Used by").map(|place| place + 1), at("Extra use"));
    assert_eq!(
        rows[at("Monthly usage").unwrap_or_default()].1,
        format!("42% used. {OPEN}")
    );
    assert_eq!(
        rows[at("Extra use").unwrap_or_default()].1,
        "On, up to $20.00 a month. This month so far: $0.00. It goes on your monthly invoice, with your plan."
    );
    let unavailable = view::rows(&view::summary(&with_budget(json!(null))));
    assert!(unavailable.contains(&(
        "Monthly usage".to_owned(),
        "Not available just now".to_owned()
    )));
    assert!(!unavailable.iter().any(|(label, _)| label == "Extra use"));
    let before = view::rows(&view::summary(&plan::parse(&answer()).expect("parses")));
    assert!(
        !before
            .iter()
            .any(|(label, _)| label.contains("usage") || label == "Extra use")
    );
}

#[test]
fn hm_t69_the_mcp_tool_gives_monthly_usage_with_the_members_of_the_contract() {
    let object = |plan: &plan::Plan| serde_json::to_value(view::summary(plan)).expect("serialises");
    let keys = |value: &Value| {
        let mut keys: Vec<String> = value
            .as_object()
            .map_or_else(Vec::new, |members| members.keys().cloned().collect());
        keys.sort();
        keys
    };
    let open = object(&with_budget(budget(&json!({}))));
    let usage = &open["monthlyUsage"];
    assert_eq!(
        keys(usage),
        [
            "categories",
            "extra",
            "note",
            "startsAgain",
            "state",
            "used",
            "usedPercent"
        ]
    );
    assert_eq!(
        keys(&usage["extra"]),
        ["cap", "currency", "note", "on", "used", "words"]
    );
    let extra = &usage["extra"];
    assert_eq!(
        [
            &usage["state"],
            &usage["usedPercent"],
            &usage["startsAgain"],
            &extra["cap"],
            &extra["used"],
            &extra["currency"]
        ],
        [
            &json!("open"),
            &json!(42),
            &json!("2026-12-01"),
            &json!(2000),
            &json!(0),
            &json!("USD")
        ]
    );
    let none = object(&with_budget(budget(&json!({ "state": "no_budget" }))));
    assert_eq!(
        keys(&none["monthlyUsage"]),
        ["note", "startsAgain", "state", "used"]
    );
    let bad = object(&with_budget(json!(null)));
    assert_eq!(
        bad["monthlyUsage"],
        json!({ "state": "unavailable", "used": "Not available just now" })
    );
    let before = object(&plan::parse(&answer()).expect("parses"));
    assert!(before.get("monthlyUsage").is_none() && before.get("soFar").is_some());
}

#[test]
fn hm_t72_the_categories_add_the_further_hubs_and_keep_the_order_and_names_of_the_meter() {
    let used = |parts: Value| {
        let usage = summary(&parse(&budget(&json!({ "parts": parts }))));
        view_row(&usage)
    };
    assert_eq!(
        used(json!([
            { "part": "inference", "always_on": false, "percent": 0 },
            { "part": "storage", "always_on": true, "percent": 3 },
            { "part": "compute", "always_on": false, "percent": 12 },
            { "part": "hub", "hub": "h2", "always_on": true, "percent": 20 },
            { "part": "hub", "hub": "h3", "always_on": true, "percent": 5 },
        ]))
        .as_deref(),
        Some("Extra hubs 25%, Compute 12%, AI inference less than 1%, Other 3%")
    );
    for nothing in [
        json!([]),
        json!(null),
        json!([null, { "part": "compute" }, { "part": "compute", "percent": -1 }]),
    ] {
        assert_eq!(used(nothing), None);
    }
}

/// The text of the row "Used by".
fn view_row(usage: &super::monthly::MonthlyUsage) -> Option<String> {
    super::monthly::rows(usage)
        .into_iter()
        .find_map(|(label, text)| (label == "Used by").then_some(text))
}
