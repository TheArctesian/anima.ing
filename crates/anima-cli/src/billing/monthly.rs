//! The monthly usage of the account for the month of now (R-906, HM-T69): the member `budget` of
//! the answer of the site (`contracts/account-usage.md` Section 2.1), with the words of Settings.
//! The command line changes nothing: "Open account" stays the place to change it.

use chrono::{DateTime, Utc};
use serde::Serialize;
use serde_json::Value;

use super::categories::{self, Category};
use super::money::{Money, amount_text, currency};

const NOT_AVAILABLE: &str = "Not available just now";
const NO_BUDGET: &str =
    "Your plan includes your hub, and no monthly usage for compute, VPN exits or AI inference.";
const EXTRA_OFF: &str = "Extra use costs more than your monthly usage. It goes on your monthly invoice, with your plan. Your hub keeps running either way.";

/// The states of a monthly usage with figures.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
    Open,
    Extra,
    Paused,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExtraUse {
    on: bool,
    /// The cap a month.
    cap: Money,
    /// The extra use of the month so far.
    used: Money,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Monthly {
    /// A `null`, a `budget` of another form, or costs that are not set.
    Unavailable,
    /// The plan has no monthly usage, as the free plan.
    NoBudget { starts_again: DateTime<Utc> },
    Counted {
        state: State,
        /// A whole number; it may be above 100.
        used_percent: u64,
        /// `80`, `100` or none: the level that the month has reached.
        warning: Option<u64>,
        starts_again: DateTime<Utc>,
        extra: ExtraUse,
        /// What used it; empty before anything did (HM-T72).
        categories: Vec<Category>,
    },
}

/// What Settings shows, as `anima_billing_plan` gives it (`monthlyUsage`).
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MonthlyUsage {
    /// `no_budget`, `open`, `extra`, `paused` or `unavailable`.
    pub state: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub used_percent: Option<u64>,
    /// `YYYY-MM-DD`, in UTC.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub starts_again: Option<String>,
    /// The value of the row "Monthly usage".
    pub used: String,
    /// The hint of the row "Monthly usage"; left out when it has none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub extra: Option<ExtraSummary>,
    /// What used it, in the order of the meter; left out when nothing did (HM-T72).
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub categories: Vec<Category>,
}

/// The extra use, in the smallest unit of `currency`, with the words of the row "Extra use".
#[derive(Debug, Serialize)]
pub struct ExtraSummary {
    pub on: bool,
    pub cap: u64,
    pub used: u64,
    pub currency: String,
    pub words: String,
    pub note: String,
}

/// The monthly usage in `budget`, a member that the answer gives. A bad one is unavailable, and the
/// rest of the answer stands.
#[must_use]
pub fn parse(budget: &Value) -> Monthly {
    counted(budget).unwrap_or(Monthly::Unavailable)
}

fn counted(budget: &Value) -> Option<Monthly> {
    if budget.get("costs_set")?.as_bool() != Some(true) {
        return None;
    }
    let warning = match budget.get("warning")? {
        Value::Null => None,
        level => Some(level.as_u64().filter(|level| [80, 100].contains(level))?),
    };
    let seconds = i64::try_from(budget.get("starts_again")?.as_u64()?).ok()?;
    let starts_again = DateTime::from_timestamp(seconds, 0)?;
    let state = match budget.get("state")?.as_str()? {
        "no_budget" => return Some(Monthly::NoBudget { starts_again }),
        "open" => State::Open,
        "extra" => State::Extra,
        "paused" => State::Paused,
        _ => return None,
    };
    Some(Monthly::Counted {
        state,
        used_percent: budget.get("used_percent")?.as_u64()?,
        warning,
        starts_again,
        extra: extra_use(budget.get("extra")?)?,
        categories: categories::parse(budget.get("parts")),
    })
}

fn extra_use(extra: &Value) -> Option<ExtraUse> {
    let currency = currency(extra.get("currency")?)?;
    let money = |minor| Money {
        minor,
        currency: currency.clone(),
    };
    Some(ExtraUse {
        on: extra.get("on")?.as_bool()?,
        cap: money(extra.get("cap")?.as_u64()?),
        used: money(extra.get("used")?.as_u64()?),
    })
}

/// The words of Settings for `monthly`; amounts as "This month so far" writes its amount.
#[must_use]
pub fn summary(monthly: &Monthly) -> MonthlyUsage {
    match monthly {
        Monthly::Unavailable => MonthlyUsage {
            state: "unavailable",
            used_percent: None,
            starts_again: None,
            used: NOT_AVAILABLE.to_owned(),
            note: None,
            extra: None,
            categories: Vec::new(),
        },
        Monthly::NoBudget { starts_again } => MonthlyUsage {
            state: "no_budget",
            used_percent: None,
            starts_again: Some(starts_again.format("%Y-%m-%d").to_string()),
            used: "None".to_owned(),
            note: Some(NO_BUDGET.to_owned()),
            extra: None,
            categories: Vec::new(),
        },
        Monthly::Counted {
            state,
            used_percent,
            warning,
            starts_again,
            extra,
            categories,
        } => MonthlyUsage {
            state: match state {
                State::Open => "open",
                State::Extra => "extra",
                State::Paused => "paused",
            },
            used_percent: Some(*used_percent),
            starts_again: Some(starts_again.format("%Y-%m-%d").to_string()),
            used: used_words(*state, *used_percent),
            note: Some(usage_note(*state, *warning, starts_again, extra)),
            extra: Some(extra_summary(extra)),
            categories: categories.clone(),
        },
    }
}

/// At 100 or above the value is "All used" in every state.
fn used_words(state: State, used_percent: u64) -> String {
    match (state, used_percent) {
        (State::Open, 0) => "Less than 1% used".to_owned(),
        (State::Open, percent @ 1..100) => format!("{percent}% used"),
        _ => "All used".to_owned(),
    }
}

fn usage_note(
    state: State,
    warning: Option<u64>,
    starts_again: &DateTime<Utc>,
    extra: &ExtraUse,
) -> String {
    let day = starts_again.format("%-d %B");
    let (cap, used) = (amount_text(&extra.cap), amount_text(&extra.used));
    match (state, warning) {
        (State::Paused, _) => {
            let then = if extra.on {
                format!(
                    "You have reached your cap of extra use, {cap}. To go on now, raise the cap in your account."
                )
            } else {
                "To go on now, turn on extra use in your account.".to_owned()
            };
            format!(
                "Just-in-time use, such as compute, is paused until {day}. Your hub keeps running. {then}"
            )
        }
        (State::Extra, _) => format!(
            "Your monthly usage is used up. Extra use is on: {used} so far this month, up to {cap}."
        ),
        (State::Open, Some(80)) => format!(
            "At 100%, just-in-time use, such as compute, pauses until {day}, unless extra use is on. Your hub keeps running."
        ),
        (State::Open, _) => format!(
            "Your hub is included in your plan. Your monthly usage is for what you turn on, such as compute, and starts again on {day}."
        ),
    }
}

fn extra_summary(extra: &ExtraUse) -> ExtraSummary {
    let (cap, used) = (amount_text(&extra.cap), amount_text(&extra.used));
    let (words, note) = if extra.on {
        (
            format!("On, up to {cap} a month"),
            format!("This month so far: {used}. It goes on your monthly invoice, with your plan."),
        )
    } else {
        ("Off".to_owned(), EXTRA_OFF.to_owned())
    };
    ExtraSummary {
        on: extra.on,
        cap: extra.cap.minor,
        used: extra.used.minor,
        currency: extra.cap.currency.clone(),
        words,
        note,
    }
}

/// The rows of the text of `anima billing`: the value and the hint of each row as two sentences.
#[must_use]
pub fn rows(usage: &MonthlyUsage) -> Vec<(String, String)> {
    let sentences = |value: &str, hint: Option<&str>| {
        hint.map_or_else(|| value.to_owned(), |hint| format!("{value}. {hint}"))
    };
    let mut rows = vec![(
        "Monthly usage".to_owned(),
        sentences(&usage.used, usage.note.as_deref()),
    )];
    if !usage.categories.is_empty() {
        rows.push(("Used by".to_owned(), categories::words(&usage.categories)));
    }
    if let Some(extra) = &usage.extra {
        rows.push((
            "Extra use".to_owned(),
            sentences(&extra.words, Some(&extra.note)),
        ));
    }
    rows
}
