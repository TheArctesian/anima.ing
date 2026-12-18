//! The answer of the billing address of Grok (AU-21, R-NEW-groklimits), read as T3 Code reads it:
//! `config.creditUsagePercent` is the used share of the current period of the plan, and
//! `config.currentPeriod` gives its kind (`USAGE_PERIOD_TYPE_WEEKLY`, `..._MONTHLY`) and its end,
//! which is the reset. The answer is untrusted: only these fields are read, and an answer of
//! another form gives no limit.

use chrono::{DateTime, Utc};
use serde::Deserialize;
use serde_json::Value;

use crate::agent_usage::account::Limit;

/// The one address that the token of the Grok sign-in goes to.
pub const BILLING_URL: &str = "https://cli-chat-proxy.grok.com/v1/billing?format=credits";

/// The host of [`BILLING_URL`]: the request goes to no other host.
pub const BILLING_HOST: &str = "cli-chat-proxy.grok.com";

/// The most bytes of an answer that are read: the answer is a few hundred bytes.
pub const MAX_BILLING_BYTES: usize = 64 * 1024;

const WEEKLY: &str = "weekly";
const MONTHLY: &str = "monthly";
/// The window of a period of another kind, as T3 Code labels it.
const SUBSCRIPTION: &str = "subscription";

#[derive(Deserialize)]
struct Answer {
    config: Option<Config>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Config {
    credit_usage_percent: Option<f64>,
    current_period: Option<Period>,
}

#[derive(Deserialize)]
struct Period {
    #[serde(rename = "type")]
    kind: Option<String>,
    /// T3 Code takes any value here and reads only a text.
    start: Option<Value>,
    end: Option<String>,
}

/// The limit of the plan in the answer `body`; `None` when the answer is not of the known form or
/// gives no used share. With no `creditUsagePercent`, a weekly or monthly period whose start is
/// before its end is 0 % used, as T3 Code reads it.
#[must_use]
pub fn plan_limit(body: &[u8]) -> Option<Limit> {
    let config = serde_json::from_slice::<Answer>(body).ok()?.config?;
    let period = config.current_period.as_ref();
    let window = match period
        .and_then(|period| period.kind.as_deref())
        .map(|kind| kind.strip_prefix("USAGE_PERIOD_TYPE_").unwrap_or(kind))
    {
        Some("WEEKLY") => WEEKLY,
        Some("MONTHLY") => MONTHLY,
        _ => SUBSCRIPTION,
    };
    let start = period
        .and_then(|period| period.start.as_ref())
        .and_then(Value::as_str)
        .and_then(time);
    let end = period
        .and_then(|period| period.end.as_deref())
        .and_then(time);
    let dated = window != SUBSCRIPTION && start.zip(end).is_some_and(|(start, end)| start < end);
    let used = config
        .credit_usage_percent
        .or(dated.then_some(0.0))
        .filter(|used| used.is_finite())?;
    Some(Limit {
        window: window.to_owned(),
        used_percent: Some(percent(used)),
        resets_at: end,
        reached: false,
    })
}

fn time(text: &str) -> Option<DateTime<Utc>> {
    DateTime::parse_from_rfc3339(text)
        .ok()
        .map(|at| at.with_timezone(&Utc))
}

/// A share out of range is held at the ends.
fn percent(used: f64) -> u8 {
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "the value is clamped to 0..=100 first"
    )]
    let whole = used.clamp(0.0, 100.0).round() as u8;
    whole
}
