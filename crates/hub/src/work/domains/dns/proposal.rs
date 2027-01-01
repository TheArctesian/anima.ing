//! What Anima may write: the rules of a name, a value and a conflict, what a person approves, and
//! whether a write arrived. Pure.

use std::{
    fmt::Write as _,
    net::{Ipv4Addr, Ipv6Addr},
};

use chrono::{DateTime, TimeDelta, Utc};
use sha2::{Digest as _, Sha256};

use super::{
    error::Error,
    model::{Action, Change, ChangeState, Content, Record, RecordKind},
};
use crate::ids::DnsChangeId;

/// One text of a TXT record; a longer one comes back in parts.
const MOST_TEXT: usize = 255;
/// After this time no write of the hub is still on its way.
const SETTLES_AFTER: TimeDelta = TimeDelta::minutes(2);

/// What a person or an agent asked for a new or replaced record.
pub(super) struct Wanted {
    pub kind: RecordKind,
    pub name: String,
    pub value: String,
    pub ttl: Option<i32>,
    pub proxied: bool,
}

const fn refuse(field: &'static str, message: &'static str) -> Error {
    Error::Input { field, message }
}

/// The record as it is written, in one form for each meaning.
pub(super) fn content(wanted: &Wanted, domain: &str) -> Result<Content, Error> {
    let name = name_in(&wanted.name, domain)?;
    let value = value_of(wanted.kind, wanted.value.trim())?;
    if wanted.proxied && wanted.kind == RecordKind::Txt {
        return Err(refuse(
            "proxied",
            "A TXT record cannot go through the proxy.",
        ));
    }
    if wanted.proxied && wanted.ttl.is_some() {
        return Err(refuse(
            "ttl",
            "A record through the proxy has the automatic time.",
        ));
    }
    if wanted.ttl.is_some_and(|ttl| !(60..=86_400).contains(&ttl)) {
        return Err(refuse("ttl", "Use 60 to 86400 seconds."));
    }
    Ok(Content {
        kind: wanted.kind.key().to_owned(),
        name,
        value,
        ttl: wanted.ttl,
        proxied: wanted.proxied,
    })
}

/// The full name in small letters, which must be the domain or be in it.
fn name_in(text: &str, domain: &str) -> Result<String, Error> {
    let name = text.trim().trim_end_matches('.').to_ascii_lowercase();
    let inside = name == domain
        || (name.strip_suffix(domain)).is_some_and(|left| left.len() > 1 && left.ends_with('.'));
    if !inside {
        return Err(refuse(
            "name",
            "The name must be the domain or end with it.",
        ));
    }
    if hostname(name.strip_prefix("*.").unwrap_or(&name)) {
        Ok(name)
    } else {
        Err(refuse("name", "Use letters, digits, hyphens and dots."))
    }
}

/// Labels of a DNS name; an underscore is for names such as `_acme-challenge`.
fn hostname(name: &str) -> bool {
    let label = |label: &str| {
        (1..=63).contains(&label.len())
            && !label.starts_with('-')
            && !label.ends_with('-')
            && (label.bytes()).all(|byte| {
                byte.is_ascii_lowercase() || byte.is_ascii_digit() || matches!(byte, b'-' | b'_')
            })
    };
    name.len() <= 253 && name.split('.').all(label)
}

fn value_of(kind: RecordKind, text: &str) -> Result<String, Error> {
    match kind {
        RecordKind::A => (text.parse::<Ipv4Addr>())
            .map(|address| address.to_string())
            .map_err(|_| refuse("value", "An A record needs an IPv4 address.")),
        RecordKind::Aaaa => (text.parse::<Ipv6Addr>())
            .map(|address| address.to_string())
            .map_err(|_| refuse("value", "An AAAA record needs an IPv6 address.")),
        RecordKind::Cname => {
            let target = text.trim_end_matches('.').to_ascii_lowercase();
            if target.contains('.') && hostname(&target) {
                Ok(target)
            } else {
                Err(refuse("value", "A CNAME record needs a full DNS name."))
            }
        }
        RecordKind::Txt => {
            let plain = |byte: u8| matches!(byte, b' '..=b'~') && !matches!(byte, b'"' | b'\\');
            if (1..=MOST_TEXT).contains(&text.len()) && text.bytes().all(plain) {
                Ok(text.to_owned())
            } else {
                Err(refuse(
                    "value",
                    "Use 1 to 255 plain characters with no quotation mark or backslash.",
                ))
            }
        }
    }
}

/// The records of exactly this name, in one order.
pub(super) fn at_name<'a>(records: &'a [Record], name: &str) -> Vec<&'a Record> {
    let mut at: Vec<&Record> = (records.iter())
        .filter(|record| record.content.name == name)
        .collect();
    at.sort_by(|one, other| one.id.cmp(&other.id));
    at
}

/// Why a new record cannot stand beside the records of its name.
pub(super) fn conflict(new: &Content, domain: &str, at: &[&Record]) -> Option<&'static str> {
    let kinds = |kinds: &[&str]| at.iter().any(|one| kinds.contains(&&*one.content.kind));
    if (at.iter()).any(|one| one.content.kind == new.kind && one.content.value == new.value) {
        return Some("The domain has this record already.");
    }
    if kinds(&["CNAME"]) || (new.kind == "CNAME" && !at.is_empty()) {
        return Some(
            "A CNAME record must be the only record of its name. Change it at the provider.",
        );
    }
    if new.name != domain && kinds(&["NS"]) {
        return Some("Different name servers answer for this name.");
    }
    if matches!(&*new.kind, "A" | "AAAA") && kinds(&["A", "AAAA"]) {
        return Some(
            "The name points somewhere already. Change that record at the provider, or use a different name.",
        );
    }
    None
}

/// The SHA-256 of the records of a name, so that any change of one of them shows.
pub(super) fn seen(at: &[&Record]) -> String {
    let rows: Vec<_> = (at.iter())
        .map(|one| (&one.id, &one.content, &one.note))
        .collect();
    hash(&serde_json::json!(rows))
}

/// What the approval of a person names: each part of the change.
pub(super) fn digest(change: &Change) -> String {
    hash(&serde_json::json!([
        change.id.to_string(),
        change.account.to_string(),
        change.domain,
        change.domain_name,
        match change.action {
            Action::Create => "create",
            Action::Replace => "replace",
            Action::Remove => "remove",
        },
        change.record,
        change.before,
        change.after,
        change.seen,
    ]))
}

fn hash(value: &serde_json::Value) -> String {
    let mut text = String::with_capacity(64);
    for byte in Sha256::digest(value.to_string()) {
        // Writing to a text cannot fail.
        let _ = write!(text, "{byte:02x}");
    }
    text
}

/// The note that Anima writes on a record, by which it finds the record of a lost answer.
pub(super) fn note(id: DnsChangeId) -> String {
    format!("Anima.ing {id}")
}

/// The ID of the record that shows that the change arrived, by the records of the domain now.
pub(super) fn arrived(change: &Change, records: &[Record]) -> Option<String> {
    let target = change.record.as_deref();
    match (change.action, &change.after) {
        (Action::Remove, _) => {
            let gone = !records.iter().any(|one| Some(&*one.id) == target);
            target.filter(|_| gone).map(str::to_owned)
        }
        // The note names this change. A person can have changed the value of the record since, and
        // can have copied the note to a record of their own.
        (_, Some(after)) => {
            let note = note(change.id);
            let ours = |one: &&Record| match target {
                Some(id) => one.id == id,
                None => one.content.kind == after.kind && one.content.name == after.name,
            };
            let mut found = (records.iter()).filter(|one| one.note == note).filter(ours);
            match (found.next(), found.next()) {
                (Some(only), None) => Some(only.id.clone()),
                _ => None,
            }
        }
        (_, None) => None,
    }
}

/// Whether the result of the change is open and no write is on its way.
pub(super) fn settles(change: &Change, now: DateTime<Utc>) -> bool {
    matches!(change.state, ChangeState::Writing | ChangeState::Unknown)
        && (change.approved_at).is_some_and(|at| now - at >= SETTLES_AFTER)
}

#[cfg(test)]
mod tests;
