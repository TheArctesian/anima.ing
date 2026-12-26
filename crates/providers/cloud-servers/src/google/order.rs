//! The order of a server at Compute Engine.

use serde_json::{Value, json};

use super::offer;
use crate::{FirstBoot, Order, aws::sign::sha256};

/// With no service account, so a program on the server gets no access to the project.
pub fn body(order: &Order, boot: &FirstBoot, disk: &str) -> Value {
    let zone = &order.location;
    json!({
        "name": order.name,
        "machineType": format!("zones/{zone}/machineTypes/{}", order.server_type),
        "disks": [{
            "boot": true,
            "autoDelete": true,
            "initializeParams": {
                "sourceImage": format!("projects/{}/global/images/family/{}", offer::PUBLISHER, order.image),
                "diskSizeGb": offer::DISK_GB.to_string(),
                "diskType": format!("zones/{zone}/diskTypes/{disk}"),
            },
        }],
        "networkInterfaces": [{
            "network": "global/networks/default",
            "accessConfigs": [{ "type": "ONE_TO_ONE_NAT", "name": "External NAT" }],
        }],
        "metadata": { "items": [{ "key": "user-data", "value": boot.user_data.as_str() }] },
        "labels": { "anima": "device" },
    })
}

/// Google makes one server for one identifier. It follows from the whole order, with the one-use
/// code in its user data, so the same order sent again makes no second server.
pub fn request_id(body: &Value) -> String {
    let hex = sha256(body.to_string().as_bytes());
    // The two marks of a UUID of version 8, whose other digits are free.
    format!(
        "{}-{}-8{}-8{}-{}",
        &hex[..8],
        &hex[8..12],
        &hex[12..15],
        &hex[15..18],
        &hex[18..30]
    )
}
