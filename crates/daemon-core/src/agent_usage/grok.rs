//! The lines of a Grok session file (`updates.jsonl`), read as T3 Code reads them (AU-20): a
//! `turn_completed` update is one prompt with the tokens of each model of its `modelUsage`, or of
//! its totals under the model `grok` when it names no model; a `tool_call` update is one tool
//! call. No other field of a line is kept (AIS-018). The plan limit of a Grok account is read from
//! the sign-in and the billing address of Grok ([`sign_in`], [`billing`], AU-21).

pub mod billing;
pub mod sign_in;

use std::collections::BTreeMap;
use std::path::Path;

use chrono::{DateTime, Timelike as _, Utc};
use serde::Deserialize;
use serde_json::Value;

use super::Tokens;
use super::tally::Counts;

/// The model of the totals of a turn that names no model, as T3 Code names it.
const TOTALS_MODEL: &str = "grok";

/// A `timestamp` at or below this is in seconds; above it, in milliseconds.
const LARGEST_SECONDS: f64 = 1e12;

#[derive(Deserialize)]
struct Line {
    timestamp: Option<Value>,
    params: Option<Params>,
}

#[derive(Deserialize)]
struct Params {
    update: Option<Update>,
    #[serde(rename = "_meta")]
    meta: Option<Meta>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Meta {
    agent_timestamp_ms: Option<Value>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Update {
    session_update: Option<String>,
    usage: Option<Usage>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Usage {
    #[serde(flatten)]
    totals: Counted,
    model_usage: Option<BTreeMap<String, Counted>>,
}

#[derive(Default, Deserialize)]
#[serde(rename_all = "camelCase")]
#[expect(
    clippy::struct_field_names,
    reason = "the names of Grok's usage fields"
)]
struct Counted {
    input_tokens: Option<u64>,
    output_tokens: Option<u64>,
    cached_read_tokens: Option<u64>,
    cache_creation_tokens: Option<u64>,
}

impl Counted {
    /// Grok's input includes the cache reads and writes; ours does not.
    fn tokens(&self) -> Tokens {
        let cache_read = self.cached_read_tokens.unwrap_or_default();
        let cache_write = self.cache_creation_tokens.unwrap_or_default();
        Tokens {
            input: self
                .input_tokens
                .unwrap_or_default()
                .saturating_sub(cache_read)
                .saturating_sub(cache_write),
            output: self.output_tokens.unwrap_or_default(),
            cache_read,
            cache_write,
        }
    }
}

pub(super) fn read(counts: &mut Counts, line: &[u8]) {
    let Ok(line) = serde_json::from_slice::<Line>(line) else {
        return;
    };
    let Some(params) = line.params else {
        return;
    };
    let millis = params
        .meta
        .and_then(|meta| meta.agent_timestamp_ms)
        .as_ref()
        .and_then(Value::as_f64)
        .or_else(|| {
            line.timestamp
                .as_ref()
                .and_then(Value::as_f64)
                .map(as_millis)
        });
    let Some(at) = millis.and_then(time) else {
        return;
    };
    counts.saw(at);
    let Some(update) = params.update else {
        return;
    };
    match update.session_update.as_deref() {
        Some("turn_completed") => {
            counts.prompt(at);
            if let Some(usage) = update.usage {
                turn(counts, at, &usage);
            }
        }
        Some("tool_call") => counts.tool_calls(at, 1),
        _ => {}
    }
}

fn turn(counts: &mut Counts, at: DateTime<Utc>, usage: &Usage) {
    let models: Vec<(&str, &Counted)> = match &usage.model_usage {
        Some(models) if !models.is_empty() => models
            .iter()
            .filter(|(model, _)| !model.is_empty())
            .map(|(model, counted)| (model.as_str(), counted))
            .collect(),
        _ => vec![(TOTALS_MODEL, &usage.totals)],
    };
    for (model, counted) in models {
        let tokens = counted.tokens();
        if tokens != Tokens::default() {
            counts.tokens(at, model, tokens);
        }
    }
}

fn as_millis(timestamp: f64) -> f64 {
    if timestamp <= LARGEST_SECONDS {
        timestamp * 1000.0
    } else {
        timestamp
    }
}

#[expect(
    clippy::cast_possible_truncation,
    reason = "a finite time in milliseconds is far inside i64; from_timestamp_millis bounds it"
)]
fn time(millis: f64) -> Option<DateTime<Utc>> {
    if !millis.is_finite() {
        return None;
    }
    DateTime::from_timestamp_millis(millis as i64)?.with_nanosecond(0)
}

/// The working folder that the name of a folder of `~/.grok/sessions` encodes (`%2Fhome%2Fme` is
/// `/home/me`); `None` when the name does not decode to an absolute path of UTF-8 with no NUL.
/// It is checked against the exclusions and never sent (AIS-018).
#[must_use]
pub fn working_folder(name: &str) -> Option<String> {
    let bytes = name.as_bytes();
    let mut decoded = Vec::with_capacity(bytes.len());
    let mut at = 0;
    while let Some(&byte) = bytes.get(at) {
        if byte == b'%' {
            let high = hex(*bytes.get(at + 1)?)?;
            let low = hex(*bytes.get(at + 2)?)?;
            decoded.push(high << 4 | low);
            at += 3;
        } else {
            decoded.push(byte);
            at += 1;
        }
    }
    let folder = String::from_utf8(decoded).ok()?;
    (!folder.contains('\0') && Path::new(&folder).is_absolute()).then_some(folder)
}

const fn hex(digit: u8) -> Option<u8> {
    match digit {
        b'0'..=b'9' => Some(digit - b'0'),
        b'a'..=b'f' => Some(digit - b'a' + 10),
        b'A'..=b'F' => Some(digit - b'A' + 10),
        _ => None,
    }
}
