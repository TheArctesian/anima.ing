//! The order of the cloud places of an entry (HOST-061, R-911): your hardware, then a connected
//! cloud account, then Anima Cloud. An offer that cannot take the entry is left out with its
//! reason.

use serde::{Deserialize, Serialize};
use serde_json::Value;

pub const NOT_BUILT: &str = "Ordering a machine for an application is not built (HOST-062).";
pub const NOT_ALLOWED: &str = "The licence of this application does not allow paid hosting.";
pub const NOT_READ: &str =
    "Nobody read the licence of this application, so Anima Cloud does not offer it.";
const OUT_OF_STOCK: &str = "Out of stock.";
const STOCK_UNKNOWN: &str = "Stock unknown.";
const TOO_LITTLE_MEMORY: &str = "Too little memory.";
const TOO_LITTLE_DISK: &str = "Too little disk.";
const NO_GPU: &str = "No GPU.";

/// What the entry needs of a machine, as filters of account discovery.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
pub struct Needs {
    pub memory_mib: u32,
    pub disk_gib: Option<u32>,
    /// The entry does not run without a graphics processor.
    pub gpu: bool,
}

/// What the licence of the upstream project lets Anima.ing do (HOST-059).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Licence {
    PaidHostingAllowed,
    PaidHostingNotAllowed,
    NotRead,
}

/// One offer of account discovery, as the cloud read checked it.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
pub struct Offer {
    pub id: String,
    /// `owned`, `byoc` or `managed`.
    pub model: String,
    pub region: String,
    pub arch: String,
    pub cpu: u32,
    pub memory_mib: u32,
    pub disk_gib: u32,
    pub stock: String,
    #[serde(default)]
    pub capabilities: Vec<String>,
    pub monthly_usd_cents: Option<u32>,
}

/// An offer that cannot take the entry.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct LeftOut {
    pub id: String,
    pub model: String,
    pub reason: &'static str,
}

/// The cloud places of one entry. Nothing here orders a machine.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Places {
    pub entry: String,
    /// Null when nobody read the needs: no offer is left out for memory, disk or GPU.
    pub needs: Option<Needs>,
    /// The reason of account discovery, for example `observed` or `no_match`.
    pub availability: String,
    pub revision: Option<String>,
    /// Your hardware, then a connected cloud, then Anima Cloud.
    pub places: Vec<Offer>,
    pub left_out: Vec<LeftOut>,
    pub can_order: bool,
    pub order_reason: &'static str,
}

const fn rank(model: &str) -> u8 {
    match model.as_bytes() {
        b"owned" => 0,
        b"byoc" => 1,
        _ => 2,
    }
}

fn refusal(offer: &Offer, needs: Needs, licence: Licence) -> Option<&'static str> {
    if offer.model == "managed" {
        match licence {
            Licence::PaidHostingAllowed => {}
            Licence::PaidHostingNotAllowed => return Some(NOT_ALLOWED),
            Licence::NotRead => return Some(NOT_READ),
        }
    }
    match offer.stock.as_str() {
        "available" => {}
        "unavailable" => return Some(OUT_OF_STOCK),
        _ => return Some(STOCK_UNKNOWN),
    }
    if offer.memory_mib < needs.memory_mib {
        Some(TOO_LITTLE_MEMORY)
    } else if needs.disk_gib.is_some_and(|gib| offer.disk_gib < gib) {
        Some(TOO_LITTLE_DISK)
    } else if needs.gpu && !offer.capabilities.iter().any(|name| name == "gpu") {
        Some(NO_GPU)
    } else {
        None
    }
}

/// The places of `entry` in the checked discovery `page`, in the order of R-911. An offer that
/// does not parse is left out of both lists, as the cloud read already refused a page that
/// breaks the contract.
#[must_use]
pub fn place(entry: &str, needs: Option<Needs>, licence: Licence, page: &Value) -> Places {
    let offers: Vec<Offer> = (page["offers"].as_array().into_iter().flatten())
        .filter_map(|offer| serde_json::from_value(offer.clone()).ok())
        .collect();
    let mut places = Vec::new();
    let mut left_out = Vec::new();
    for offer in offers {
        match refusal(&offer, needs.unwrap_or_default(), licence) {
            None => places.push(offer),
            Some(reason) => left_out.push(LeftOut {
                id: offer.id,
                model: offer.model,
                reason,
            }),
        }
    }
    places.sort_by_key(|offer| rank(&offer.model));
    Places {
        entry: entry.to_owned(),
        needs,
        availability: page["reason"].as_str().unwrap_or_default().to_owned(),
        revision: page["revision"].as_str().map(str::to_owned),
        places,
        left_out,
        can_order: false,
        order_reason: NOT_BUILT,
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::{Licence, NOT_ALLOWED, NOT_READ, Needs, place};

    fn offer(id: &str, model: &str, memory_mib: u32, stock: &str) -> serde_json::Value {
        json!({"id": id, "model": model, "region": "west", "arch": "amd64", "cpu": 4,
            "memory_mib": memory_mib, "disk_gib": 40, "stock": stock, "workloads": ["app"],
            "capabilities": [], "monthly_usd_cents": null})
    }

    fn page(offers: &[serde_json::Value]) -> serde_json::Value {
        json!({"version": 1, "reason": "observed", "revision": "r1", "can_order": false,
            "offers": offers})
    }

    fn ids(places: &super::Places) -> Vec<&str> {
        places
            .places
            .iter()
            .map(|offer| offer.id.as_str())
            .collect()
    }

    #[test]
    fn host_061_your_hardware_then_a_connected_cloud_then_anima_cloud() {
        let found = page(&[
            offer("anima", "managed", 8192, "available"),
            offer("mine", "byoc", 8192, "available"),
            offer("home", "owned", 8192, "available"),
        ]);
        let places = place("dawarich", None, Licence::PaidHostingAllowed, &found);
        assert_eq!(ids(&places), ["home", "mine", "anima"]);
        assert!(!places.can_order);
        assert_eq!(places.revision.as_deref(), Some("r1"));
    }

    #[test]
    fn host_061_anima_cloud_only_when_the_licence_allows_paid_hosting() {
        let found = page(&[
            offer("anima", "managed", 8192, "available"),
            offer("mine", "byoc", 8192, "available"),
        ]);
        for (licence, reason) in [
            (Licence::PaidHostingNotAllowed, NOT_ALLOWED),
            (Licence::NotRead, NOT_READ),
        ] {
            let places = place("n8n", None, licence, &found);
            assert_eq!(
                ids(&places),
                ["mine"],
                "a connected cloud is not paid hosting"
            );
            assert_eq!(places.left_out[0].reason, reason);
        }
    }

    #[test]
    fn host_061_stock_memory_disk_and_gpu_leave_an_offer_out_with_its_reason() {
        let mut gpu = offer("gpu", "owned", 16384, "available");
        gpu["capabilities"] = json!(["gpu"]);
        let found = page(&[
            offer("gone", "owned", 16384, "unavailable"),
            offer("unsure", "owned", 16384, "unknown"),
            offer("small", "owned", 4096, "available"),
            offer("plain", "owned", 16384, "available"),
            gpu,
        ]);
        let needs = Needs {
            memory_mib: 8192,
            disk_gib: Some(20),
            gpu: true,
        };
        let places = place("ollama", Some(needs), Licence::PaidHostingAllowed, &found);
        assert_eq!(ids(&places), ["gpu"]);
        let reasons: Vec<&str> = places.left_out.iter().map(|out| out.reason).collect();
        assert_eq!(
            reasons,
            [
                "Out of stock.",
                "Stock unknown.",
                "Too little memory.",
                "No GPU."
            ]
        );
        let disk = Needs {
            memory_mib: 1024,
            disk_gib: Some(80),
            gpu: false,
        };
        let places = place("immich", Some(disk), Licence::PaidHostingAllowed, &found);
        assert!(
            places
                .left_out
                .iter()
                .any(|out| out.reason == "Too little disk.")
        );
    }

    #[test]
    fn host_061_a_page_with_no_offer_keeps_its_reason() {
        let none = json!({"version": 1, "reason": "capacity_unconfigured", "offers": [],
            "can_order": false});
        let places = place("dawarich", None, Licence::NotRead, &none);
        assert_eq!(places.availability, "capacity_unconfigured");
        assert!(places.places.is_empty() && places.left_out.is_empty());
    }
}
