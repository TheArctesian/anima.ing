//! What the monthly usage of a plan is used by (HM-T72): the member `budget.parts` of
//! `contracts/account-usage.md`, with the names and the order of the meter of the application.

use serde::Serialize;
use serde_json::Value;

const NAMES: [(&str, &str); 5] = [
    ("hub", "Extra hubs"),
    ("compute", "Compute"),
    ("vpn_exit", "VPN exits"),
    ("inference", "AI inference"),
    ("other", "Other"),
];

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Category {
    /// `hub`, `compute`, `vpn_exit`, `inference`, or `other` for a kind of a newer pool.
    pub kind: &'static str,
    pub name: &'static str,
    /// Of the monthly usage of the whole plan; it may be above 100.
    pub percent: u64,
}

/// One category for each kind, with each further hub added into "Extra hubs". A part of another
/// form is left out: the total of the month does not come from here, so it still stands.
#[must_use]
pub fn parse(parts: Option<&Value>) -> Vec<Category> {
    let parts: Vec<(&str, u64)> = parts
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|part| Some((part.get("part")?.as_str()?, part.get("percent")?.as_u64()?)))
        .map(|(part, percent)| (kind_of(part), percent))
        .collect();
    NAMES
        .iter()
        .filter(|(kind, _)| parts.iter().any(|(part, _)| part == kind))
        .map(|&(kind, name)| Category {
            kind,
            name,
            percent: parts
                .iter()
                .filter(|(part, _)| *part == kind)
                .fold(0, |sum, (_, percent)| sum.saturating_add(*percent)),
        })
        .collect()
}

fn kind_of(part: &str) -> &'static str {
    NAMES
        .iter()
        .find(|(kind, _)| *kind == part)
        .map_or("other", |(kind, _)| kind)
}

/// "Compute 30%, VPN exits less than 1%".
#[must_use]
pub fn words(categories: &[Category]) -> String {
    let words: Vec<String> = categories
        .iter()
        .map(|category| match category.percent {
            0 => format!("{} less than 1%", category.name),
            percent => format!("{} {percent}%", category.name),
        })
        .collect();
    words.join(", ")
}
