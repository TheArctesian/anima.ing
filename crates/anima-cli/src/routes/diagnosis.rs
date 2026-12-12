//! Explain existing route observations without starting a proof check.

use serde::Serialize;
use serde_json::{Value, json};

#[derive(Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
enum Dns {
    NotChecked,
    NotVerified,
    Proven,
    Lost,
    Unknown,
}

#[derive(Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
enum Blocker {
    Proof,
    MachineConsent,
    ApplicationRecord,
    Certificate,
    NoneReported,
    Unknown,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Diagnosis {
    dns: Dns,
    next_blocker: Blocker,
    #[serde(skip_serializing_if = "Option::is_none")]
    transport_note: Option<&'static str>,
}

impl Diagnosis {
    pub(crate) fn read(route: &Value) -> Self {
        let dns = match route.get("proof").and_then(Value::as_str) {
            Some("WAITING") => match route.get("checkedAt") {
                Some(Value::Null) => Dns::NotChecked,
                Some(Value::String(_)) => Dns::NotVerified,
                _ => Dns::Unknown,
            },
            Some("PROVEN") => Dns::Proven,
            Some("LOST") => Dns::Lost,
            _ => Dns::Unknown,
        };
        let next_blocker = match route.get("waitsFor") {
            Some(Value::Null) => Blocker::NoneReported,
            Some(Value::String(code)) => match code.as_str() {
                "PROOF" => Blocker::Proof,
                "MACHINE_CONSENT" => Blocker::MachineConsent,
                "APPLICATION_RECORD" => Blocker::ApplicationRecord,
                "CERTIFICATE" => Blocker::Certificate,
                _ => Blocker::Unknown,
            },
            _ => Blocker::Unknown,
        };
        let transport_note = match route.get("kind").and_then(Value::as_str) {
            Some("REDIRECT") => Some(
                "The Hub uses HTTPS to return the fixed destination. It does not connect to the associated application.",
            ),
            Some("TCP_STREAM") => Some(
                "The Hub forwards TCP from its listen port. The application handles its own encryption and sign-in.",
            ),
            Some("UDP_STREAM") => Some(
                "The Hub forwards UDP from its listen port over its own network. UDP is unavailable through the Link.",
            ),
            _ => None,
        };
        Self {
            dns,
            next_blocker,
            transport_note,
        }
    }

    pub(crate) fn dns_note(&self) -> &'static str {
        match self.dns {
            Dns::NotChecked => "No DNS proof check recorded.",
            Dns::NotVerified => {
                "The last check did not verify DNS proof. The Hub cannot identify the cause."
            }
            Dns::Proven => "The Hub reports this name as proven.",
            Dns::Lost => "The Hub withdrew previously verified DNS proof.",
            Dns::Unknown => "The Hub did not report a recognized proof state.",
        }
    }
}

pub(super) fn record<T: Serialize>(route: &T) -> crate::output::Table {
    let mut table = super::shown::record(route);
    let value = serde_json::to_value(route).unwrap_or_default();
    if let Some(note) = Diagnosis::read(&value).transport_note {
        table.pair("Transport", note);
    }
    table
}

pub(crate) fn document<T: Serialize>(route: &T) -> Value {
    let route = serde_json::to_value(route).unwrap_or_default();
    let diagnosis = Diagnosis::read(&route);
    json!({ "route": route, "diagnosis": diagnosis })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn h111_distinguishes_unchecked_and_unsuccessful_from_lost_proof() {
        for (proof, checked_at, expected) in [
            ("WAITING", Value::Null, Dns::NotChecked),
            ("WAITING", json!("2026-12-11T18:09:00Z"), Dns::NotVerified),
            ("LOST", json!("2026-12-11T18:09:00Z"), Dns::Lost),
            ("PROVEN", json!("2026-12-11T18:09:00Z"), Dns::Proven),
        ] {
            let diagnosis = Diagnosis::read(&json!({
                "proof": proof, "checkedAt": checked_at, "waitsFor": "APPLICATION_RECORD"
            }));
            assert_eq!(diagnosis.dns, expected);
            assert_eq!(diagnosis.next_blocker, Blocker::ApplicationRecord);
        }
        assert_eq!(Diagnosis::read(&json!({})).next_blocker, Blocker::Unknown);
        assert_eq!(
            Diagnosis::read(&json!({"waitsFor": null})).next_blocker,
            Blocker::NoneReported
        );
    }
}
