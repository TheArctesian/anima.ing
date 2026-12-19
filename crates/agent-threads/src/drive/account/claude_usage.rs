//! The answer of Claude Code to the control request `get_usage` (AU-19, AIS-022): the limits of
//! the account with no turn, as T3 Code reads them. Measured with Claude Code 2.1.341 on
//! 2026-12-17: `rate_limits` holds each window as `{"utilization", "resets_at"}`, with
//! `utilization` from 0 to 100 and `resets_at` as an RFC 3339 time, or `null` for a window that
//! the plan does not have; `model_scoped` holds the weekly window of one model.

use chrono::DateTime;
use serde_json::Value;

use super::{AccountFacts, Limit, MAX_LIMITS, percent};

/// The windows of `rate_limits` that are a limit of the account, in the order shown.
const WINDOWS: [&str; 4] = [
    "five_hour",
    "seven_day",
    "seven_day_opus",
    "seven_day_sonnet",
];

/// The member `response` of the answer to `get_usage`; `None` when the program has no limits
/// to give (`rate_limits_available` is false, as for a key of the API).
#[must_use]
pub fn claude_usage(response: &Value) -> Option<AccountFacts> {
    if response["rate_limits_available"] != true {
        return None;
    }
    let windows = &response["rate_limits"];
    let mut limits: Vec<Limit> = WINDOWS
        .iter()
        .filter_map(|name| window((*name).to_owned(), &windows[*name]))
        .collect();
    let scoped = windows["model_scoped"].as_array().into_iter().flatten();
    for entry in scoped {
        let Some(name) = entry["display_name"].as_str().and_then(model_window) else {
            continue;
        };
        if limits.iter().any(|limit| limit.window == name) {
            continue;
        }
        limits.extend(window(name, entry));
    }
    limits.truncate(MAX_LIMITS);
    AccountFacts {
        limits,
        ..AccountFacts::default()
    }
    .some()
}

/// One window; `None` for a window with no `utilization`.
fn window(name: String, window: &Value) -> Option<Limit> {
    let used = window["utilization"].as_f64()?;
    let resets_at = window["resets_at"]
        .as_str()
        .and_then(|at| DateTime::parse_from_rfc3339(at).ok())
        .map(|at| at.timestamp());
    Some(Limit {
        window: name,
        used_percent: Some(percent(used)),
        resets_at,
        reached: used >= 100.0,
    })
}

/// The name of the weekly window of one model (`Fable` gives `seven_day_fable`), in the letters
/// that the hub takes for a window; `None` for a name with no letter or digit.
fn model_window(display_name: &str) -> Option<String> {
    let model: String = display_name
        .chars()
        .filter(char::is_ascii_alphanumeric)
        .map(|each| each.to_ascii_lowercase())
        .take(20)
        .collect();
    (!model.is_empty()).then(|| format!("seven_day_{model}"))
}
