//! Synthetic account observations. No account, billing or provider service is called. The page
//! has the v1 discovery fields with the proposed `hub` and offer `device` fields of H174.

use serde_json::{Value, json};

use super::comparison::Context;
use crate::hub::start;

pub(super) const HUB: &str = "hub-a";
pub(super) const ACCOUNT: &str = "account-sign-in-a";
pub(super) const X86_64: &str = "LINUX_X86_64";

pub(super) fn now() -> u64 {
    u64::try_from(start().timestamp()).unwrap()
}

/// A public source build of `project` for x86-64, read with the build workload.
pub(super) fn context(project: &Value) -> Context {
    Context {
        project: project.as_str().unwrap().to_owned(),
        account: ACCOUNT,
        hub: HUB,
        target: X86_64,
        workload: "build",
        private_source: false,
    }
}

pub(super) fn offer(id: &str, model: &str, device: Option<&str>) -> Value {
    let mut offer = json!({
        "id": id, "model": model, "region": "west", "arch": "x86_64", "cpu": 4,
        "memory_mib": 8192, "disk_gib": 80, "stock": "available", "workloads": ["build"],
        "capabilities": ["container"], "monthly_usd_cents": null
    });
    if let Some(device) = device {
        offer["device"] = json!(device);
    }
    offer
}

/// Observed ten seconds ago, valid for one more minute.
pub(super) fn page(now: u64, offers: Vec<Value>) -> Value {
    json!({
        "version": 1, "reason": "observed", "can_order": false, "hub": HUB, "revision": "r1",
        "observed_at": now - 10, "expires_at": now + 60, "offers": offers
    })
}
