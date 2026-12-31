//! `anima cloud account`, `anima cloud server` and their tools (CVM-030).

mod accounts;
mod importing;
mod servers;
mod several;
mod tools;

use serde_json::{Value, json};

use crate::kit::fake_hub::{FakeHub, data};

const TOKEN: &str = "login-token-for-cloud-tests";
const ACCOUNT: &str = "0190a000-0000-7000-8011-000000000001";
const SERVER: &str = "0190a000-0000-7000-8012-000000000001";

fn account() -> Value {
    json!({ "id": ACCOUNT, "label": "Work", "state": "CONNECTED", "fault": null,
            "connectedAt": "2026-12-23T09:00:00Z", "currency": "EUR", "monthlyLimit": 20.0,
            "mostServers": 10, "monthlyCost": 4.0, "unpricedServers": 0,
            "provider": { "key": "hetzner", "name": "Hetzner Cloud", "sizedByHand": false } })
}

fn server(state: &str, fault: Option<&str>) -> Value {
    json!({ "id": SERVER, "name": "web-1", "providerName": "web-1",
            "providerId": "40", "imported": false, "type": "cx23", "location": "fsn1", "state": state,
            "fault": fault, "takesInstall": state == "FAILED", "createdAt": "2026-12-23T09:00:00Z", "monthly": 4.0,
            "deleteAt": "2026-12-24T09:00:00Z", "idleMinutes": null, "endFault": null,
            "device": (state == "JOINED").then(|| json!({ "id": "device-1", "name": "web-1" })),
            "account": account() })
}

/// What the hub answers for an account with one type in one of two places.
fn answers(hub: &FakeHub) {
    hub.answer(
        "CloudAccounts",
        data(json!({ "cloudAccounts": [account()] })),
    );
    hub.answer(
        "CloudAccountOptions",
        data(json!({ "cloudAccountOptions": {
            "currency": "EUR",
            "locations": [{ "id": "fsn1", "name": "Falkenstein" }, { "id": "ash", "name": "Ashburn" }],
            "types": [{ "id": "cx23", "name": "CX23", "cores": 2, "memoryMb": 4096, "diskGb": 40,
                        "prices": [{ "location": "fsn1", "hourly": 0.0066, "monthly": 4.0 }] }],
            "images": [{ "id": "ubuntu-24.04", "name": "Ubuntu 24.04", "location": null }],
            "sshKeys": [{ "id": "7", "name": "laptop" }],
        }})),
    );
    hub.answer(
        "CloudServerCreate",
        data(json!({ "createCloudServer": server("CREATING", None) })),
    );
    hub.answer(
        "CloudServerDelete",
        data(json!({ "deleteCloudServer": SERVER })),
    );
}

fn follows(hub: &FakeHub, last: &Value) {
    hub.answer("CloudServers", data(json!({ "cloudServers": [last] })));
}
