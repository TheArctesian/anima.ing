//! Explicit response types exclude account identifiers, activation grants and peer material.
use super::{Read, tag};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Deserialize, Serialize)]
struct Offer {
    id: String,
    model: String,
    region: String,
    arch: String,
    cpu: u32,
    memory_mib: u32,
    disk_gib: u32,
    stock: String,
    workloads: Vec<String>,
    capabilities: Vec<String>,
    monthly_usd_cents: Option<u32>,
}
impl Offer {
    fn valid(&self) -> bool {
        matches!(self.model.as_str(), "managed" | "byoc" | "owned")
            && matches!(self.stock.as_str(), "available" | "unavailable" | "unknown")
            && self.cpu > 0
            && self.memory_mib > 0
            && self.workloads.len() <= 32
            && self.capabilities.len() <= 32
            && [&self.id, &self.region, &self.arch]
                .into_iter()
                .chain(&self.workloads)
                .chain(&self.capabilities)
                .all(|s| tag(s))
    }
}
#[derive(Deserialize, Serialize)]
struct Page {
    version: u8,
    reason: String,
    can_order: bool,
    offers: Vec<Offer>,
    revision: Option<String>,
    observed_at: Option<u64>,
    expires_at: Option<u64>,
}
fn discovery(data: Value) -> Option<Value> {
    let page: Page = serde_json::from_value(data).ok()?;
    if page.can_order || page.offers.len() > 256 || !page.offers.iter().all(Offer::valid) {
        return None;
    }
    match page.reason.as_str() {
        "observed" | "no_match" => {
            if page.offers.is_empty() != (page.reason == "no_match")
                || !tag(page.revision.as_deref()?)
            {
                return None;
            }
            let now = SystemTime::now().duration_since(UNIX_EPOCH).ok()?.as_secs();
            if page.observed_at? > now
                || page.expires_at? <= now
                || page.expires_at?.checked_sub(page.observed_at?)? > 300
            {
                return Some(
                    json!({"version":1,"reason":"refresh_required","offers":[],"can_order":false}),
                );
            }
        }
        "capacity_unconfigured"
        | "hub_unavailable"
        | "plan_ineligible"
        | "inventory_unavailable"
        | "refresh_required"
            if page.offers.is_empty() && page.revision.is_none() => {}
        _ => return None,
    }
    Some(json!(page))
}
pub(super) fn project(read: &Read, data: Value) -> Option<Value> {
    if data["version"] != 1 {
        return None;
    }
    let Read::Status(s) = read else {
        return discovery(data);
    };
    let state = data["state"].as_str()?;
    let settlement = data["settlement"].as_str()?;
    let remove_at = data["remove_at"].as_u64()?;
    if data["request"] != s.request
        || remove_at == 0
        || !matches!(
            state,
            "requested"
                | "status_unknown"
                | "refused"
                | "dispatch_pending"
                | "enrolling"
                | "enrolled"
                | "ready"
                | "terminating"
                | "revocation_unconfirmed"
                | "retired"
        )
    {
        return None;
    }
    if !matches!(
        (state, settlement),
        (
            "retired",
            "invoice_pending" | "compute_reconciled" | "settled"
        ) | (_, "pending")
    ) {
        return None;
    }
    let compute_cents = if matches!(settlement, "compute_reconciled" | "settled") {
        Some(data["compute_cents"].as_u64().filter(|n| *n < 1000)?)
    } else {
        None
    };
    Some(
        json!({"version":1,"state":state,"settlement":settlement,"remove_at":remove_at,"compute_cents":compute_cents}),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cloud::{Query, Status};
    #[test]
    fn excludes_authority_and_rejects_retargeting() {
        let read = Read::Status(Status {
            request: "a".repeat(32),
        });
        let mut raw = json!({"version":1,"request":"a".repeat(32),"state":"ready","settlement":"pending","remove_at":900,"target_key":"private","credential":"secret"});
        let result = project(&read, raw.clone()).unwrap();
        assert_eq!(
            result,
            json!({"version":1,"state":"ready","settlement":"pending","remove_at":900,"compute_cents":null})
        );
        raw["request"] = json!("b".repeat(32));
        assert!(project(&read, raw).is_none());
        assert!(
            serde_json::from_value::<Status>(
                json!({"request":"a".repeat(32),"action":"terminate"})
            )
            .is_err()
        );
    }
    #[test]
    fn discovery_is_a_filtered_read_only() {
        let q: Query = serde_json::from_value(json!({"model":"owned","min_cpu":2})).unwrap();
        let read = Read::Resources(q);
        assert!(read.valid());
        assert_eq!(
            read.request(),
            ("resources", json!({"model":"owned","min_cpu":2}))
        );
        assert!(serde_json::from_value::<Query>(json!({"hub":"other"})).is_err());
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs();
        let mut page = json!({"version":1,"reason":"observed","revision":"r1","observed_at":now,"expires_at":now+60,
        "can_order":false,"vpn_review":{"request":"private"},"offers":[{"id":"small","model":"owned","region":"west","arch":"arm64","cpu":2,"memory_mib":1024,"disk_gib":10,"stock":"available","workloads":["vpn"],"capabilities":[],"provider":"private"}]});
        assert!(
            !project(&read, page.clone())
                .unwrap()
                .to_string()
                .contains("private")
        );
        page["expires_at"] = json!(now);
        assert_eq!(project(&read, page).unwrap()["reason"], "refresh_required");
    }
    #[test]
    fn h174_discovery_refreshes_future_and_long_lived_pages_and_drops_machine_binding() {
        let read = Read::Resources(Query::default());
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs();
        let page = |observed_at: u64, expires_at: u64| {
            json!({"version":1,"reason":"observed","revision":"r1","observed_at":observed_at,
            "expires_at":expires_at,"can_order":false,"hub":"hub-a","offers":[{"id":"rack",
            "model":"owned","region":"west","arch":"x86_64","cpu":2,"memory_mib":1024,
            "disk_gib":10,"stock":"unavailable","workloads":["build"],"capabilities":[],
            "device":"0190a000-0000-7000-8002-000000000002"}]})
        };
        for (observed_at, expires_at) in [(now + 120, now + 180), (now - 1, now + 300)] {
            let refreshed = project(&read, page(observed_at, expires_at)).unwrap();
            assert_eq!(refreshed["reason"], "refresh_required");
            assert_eq!(refreshed["offers"], json!([]));
        }
        let kept = project(&read, page(now - 1, now + 60)).unwrap();
        assert_eq!(kept["offers"][0]["stock"], "unavailable");
        assert!(kept.get("hub").is_none() && kept["offers"][0].get("device").is_none());
        let mut ordered = page(now - 1, now + 60);
        ordered["can_order"] = json!(true);
        assert!(project(&read, ordered).is_none());
    }
}
