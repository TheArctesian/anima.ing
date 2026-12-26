use serde_json::{Value, json};

use super::{COMPUTE, account, at, get, signed_in};
use crate::{Method, tests::fake::Fake};

fn size(name: &str, changes: &[(&str, &str)]) -> Value {
    let mut all = vec![
        ("vCPUs", "2"),
        ("MemoryGB", "0.5"),
        ("CpuArchitectureType", "x64"),
        ("HyperVGenerations", "V1,V2"),
    ];
    for change in changes {
        all.retain(|(name, _)| *name != change.0);
        all.push(*change);
    }
    let all: Vec<Value> = all
        .iter()
        .map(|(name, value)| json!({ "name": name, "value": value }))
        .collect();
    json!({ "resourceType": "virtualMachines", "name": name, "capabilities": all, "restrictions": [] })
}

fn sold() -> Fake {
    let mut refused = size("Standard_D2s_v5", &[]);
    refused["restrictions"] =
        json!([{ "type": "Location", "reasonCode": "NotAvailableForSubscription" }]);
    let sizes = json!({ "value": [
        { "resourceType": "disks", "name": "Premium_LRS" }, refused,
        size("Standard_B1s", &[("vCPUs", "1")]), size("Standard_F2s_v2", &[]),
        size("Standard_D2ps_v5", &[("CpuArchitectureType", "Arm64")]),
        size("Standard_D2", &[("HyperVGenerations", "V1")]),
        size("Standard_D2s_v6", &[("DiskControllerTypes", "NVMe")]),
        size("Standard_DC2s_v3", &[]), size("Standard_E64s_v5", &[("vCPUs", "64")]),
    ], "nextLink": null });
    let filter = "location%20eq%20%27westeurope%27";
    let fake = get(
        signed_in(),
        &format!("providers/Microsoft.Compute/skus?api-version=2021-07-01&$filter={filter}"),
        &sizes,
    );
    let key = json!({ "value": [{ "id": "/subscriptions/sub-1/resourceGroups/KEYS/providers/Microsoft.Compute/sshPublicKeys/laptop", "name": "laptop" }] });
    let mut fake = get(
        fake,
        &format!("providers/Microsoft.Compute/sshPublicKeys?{COMPUTE}"),
        &key,
    );
    for (offer, status, kinds) in [
        ("ubuntu-26_04-lts", 404, json!({})),
        (
            "ubuntu-24_04-lts",
            200,
            json!([{ "name": "server-arm64" }, { "name": "server" }]),
        ),
        (
            "0001-com-ubuntu-server-jammy",
            200,
            json!([{ "name": "22_04-lts" }]),
        ),
    ] {
        let path = format!(
            "providers/Microsoft.Compute/locations/westeurope/publishers/Canonical/artifacttypes/vmimage/offers/{offer}/skus?{COMPUTE}"
        );
        fake = fake.on(Method::Get, &at(&path), (status, &kinds.to_string()));
    }
    fake
}

fn prices_of(start: &str, items: &Value) -> (String, String) {
    let filter = format!(
        "serviceName eq 'Virtual Machines' and priceType eq 'Consumption' and armRegionName eq 'westeurope' and startswith(productName, 'Virtual Machines') and startswith(armSkuName, '{start}')"
    );
    let filter = filter
        .replace(' ', "%20")
        .replace('\'', "%27")
        .replace('(', "%28")
        .replace(')', "%29")
        .replace(',', "%2C");
    let url = format!("https://prices.azure.com/api/retail/prices?$filter={filter}&$skip=0");
    (
        url,
        json!({ "Items": items, "NextPageLink": null }).to_string(),
    )
}

#[tokio::test]
async fn cvm_030_the_offer_has_the_sizes_that_anima_runs_on_with_the_price_of_linux() {
    // As the public list writes them (December 2026).
    let row = |product: &str, meter: &str, price: f64| json!({ "armSkuName": "Standard_B1s", "productName": product, "meterName": meter, "unitOfMeasure": "1 Hour", "retailPrice": price });
    let (url, body) = prices_of(
        "Standard_B",
        &json!([
            row("Virtual Machines BS Series", "B1s", 0.012),
            row("Virtual Machines BS Series Windows", "B1s", 0.016),
            row("Virtual Machines BS Series", "B1s Spot", 0.002),
            row("Virtual Machines BS Series", "B1s Low Priority", 0.003),
        ]),
    );
    let fake = sold().on(Method::Get, &url, (200, &body));
    let offer = account(&fake).offer().await.expect("an offer");
    let names: Vec<&str> = offer.types.iter().map(|one| one.id.as_str()).collect();
    assert_eq!(names, ["Standard_B1s", "Standard_F2s_v2"]);
    assert_eq!(offer.types[0].memory_mb, 512);
    assert_eq!(offer.types[0].prices[0].hourly, Some(0.012));
    assert_eq!(offer.types[1].prices[0].hourly, None);
    assert_eq!(offer.images.len(), 1);
    assert_eq!(offer.images[0].id, "ubuntu-24_04-lts");
    assert_eq!(offer.ssh_keys[0].id, "KEYS/laptop");
    // The price list is open to all, so it gets no token.
    let asked = fake
        .asked()
        .into_iter()
        .find(|one| one.url == url)
        .expect("asked");
    assert_eq!(asked.header("authorization"), "");
}
