mod offer;
mod order;

use serde_json::{Value, json};

use super::fake::{Asked, Fake, credentials};
use crate::{Method, Provider, ProviderError, ServerAccount, ServerState, open};

const TOKENS: &str = "https://login.microsoftonline.com/tenant-1/oauth2/v2.0/token";
const SUBSCRIPTION: &str = "https://management.azure.com/subscriptions/sub-1";
const COMPUTE: &str = "api-version=2024-07-01";
const RESOURCES: &str = "api-version=2021-04-01";
const MACHINES: &str = "providers/Microsoft.Compute/virtualMachines";
const OWN: &str = "anima-web-1-0a1b2c3d";
const OWN_ID: &str = "anima-web-1-0a1b2c3d/web-1";
const OTHER_ID: &str = "shop/db/11aa";

fn account(fake: &Fake) -> Box<dyn ServerAccount + '_> {
    let values = [
        ("tenant_id", "tenant-1"),
        ("client_id", "client-1"),
        ("client_secret", "s3cret~+"),
        ("subscription_id", "sub-1"),
        ("region", "westeurope"),
    ];
    open(Provider::Azure, credentials(&values), fake).expect("an account")
}

fn signed_in() -> Fake {
    Fake::default().on(Method::Post, TOKENS, (200, r#"{"access_token":"t0ken"}"#))
}

fn at(path: &str) -> String {
    format!("{SUBSCRIPTION}/{path}")
}

fn get(fake: Fake, path: &str, answer: &Value) -> Fake {
    fake.on(Method::Get, &at(path), (200, &answer.to_string()))
}

fn after(fake: &Fake) -> Vec<Asked> {
    let asked = fake.asked().into_iter();
    asked.filter(|one| one.url != TOKENS).collect()
}

fn machine_path(group: &str, name: &str) -> String {
    format!("resourceGroups/{group}/{MACHINES}/{name}?{COMPUTE}")
}

fn group_path(group: &str) -> String {
    format!("resourcegroups/{group}?{RESOURCES}")
}

fn deployment_path(group: &str) -> String {
    format!("resourcegroups/{group}/providers/Microsoft.Resources/deployments/anima?{RESOURCES}")
}

/// Azure writes the group in letters of any case.
fn machine(group: &str, name: &str, tags: &Value) -> Value {
    let id = format!(
        "/subscriptions/sub-1/resourceGroups/{}/{MACHINES}/{name}",
        group.to_uppercase()
    );
    let interface = format!(
        "/subscriptions/sub-1/resourceGroups/{group}/providers/Microsoft.Network/networkInterfaces/{name}-nic"
    );
    json!({ "id": id, "name": name, "location": "westeurope", "tags": tags, "properties": {
        "vmId": "11AA", "provisioningState": "Succeeded",
        "hardwareProfile": { "vmSize": "Standard_B2s" },
        "storageProfile": { "osDisk": { "deleteOption": "Detach" } },
        "networkProfile": { "networkInterfaces": [{ "id": interface }] },
        "instanceView": { "statuses": [{ "code": "ProvisioningState/succeeded" }, { "code": "PowerState/running" }] },
    } })
}

fn tags(group: &str) -> Value {
    json!({ "anima": "device", "anima-group": group, "anima-server": "web-1" })
}

fn group(name: &str, state: &str) -> Value {
    json!({ "name": name, "location": "westeurope", "tags": tags(name), "properties": { "provisioningState": state } })
}

fn addresses(fake: Fake) -> Fake {
    let of = |name: &str, ip: &str| {
        json!({ "properties": { "ipAddress": ip, "ipConfiguration": {
        "id": format!("/subscriptions/sub-1/resourceGroups/shop/providers/Microsoft.Network/networkInterfaces/{name}/ipConfigurations/main") } } })
    };
    let list = json!({ "value": [of("db-nic2", "203.0.113.8"), of("DB-nic", "203.0.113.9")] });
    get(
        fake,
        "providers/Microsoft.Network/publicIPAddresses?api-version=2024-05-01",
        &list,
    )
}

#[tokio::test]
async fn cvm_030_a_connect_registers_the_services_and_the_secret_is_only_in_the_sign_in() {
    let mut fake = get(
        signed_in(),
        &format!("{MACHINES}?{COMPUTE}"),
        &json!({ "value": [] }),
    );
    for name in ["Microsoft.Compute", "Microsoft.Network"] {
        let path = format!("providers/{name}/register?{RESOURCES}");
        fake = fake.on(Method::Post, &at(&path), (200, "{}"));
    }
    let connected = account(&fake).connect().await.expect("connected");
    assert_eq!(connected.label, "Azure West Europe (Netherlands)");
    assert!(fake.asked()[0].body.contains("client_secret=s3cret~%2B&"));
    for asked in after(&fake) {
        assert_eq!(asked.header("authorization"), "Bearer t0ken");
        assert!(!asked.url.contains("s3cret") && !asked.body.contains("s3cret"));
    }
}

#[tokio::test]
async fn cvm_030_a_wrong_secret_and_a_missing_role_are_told_apart() {
    let refusal = (401, r#"{"error":"invalid_client"}"#);
    let fake = Fake::default().on(Method::Post, TOKENS, refusal);
    let answer = account(&fake).connect().await.err();
    assert_eq!(answer, Some(ProviderError::SignIn));
    let path = format!("providers/Microsoft.Compute/register?{RESOURCES}");
    let missing = (
        404,
        r#"{"error":{"code":"SubscriptionNotFound","message":"x"}}"#,
    );
    let fake = signed_in().on(Method::Post, &at(&path), missing);
    let answer = account(&fake).connect().await.err().expect("a refusal");
    assert!(answer.to_string().contains("the role Contributor"));
}

fn listed(groups: &Value) -> Fake {
    let mut own = machine(OWN, "web-1", &tags(OWN));
    let mut far = machine("shop", "far", &json!({}));
    far["location"] = json!("eastus");
    let mut other = machine("shop", "db", &json!({}));
    let states = json!({ "value": [own.clone(), other.clone(), far.clone()] });
    for one in [&mut own, &mut other, &mut far] {
        one["properties"]["instanceView"] = Value::Null;
    }
    let second = at(&format!("{MACHINES}?{COMPUTE}&$skiptoken=2"));
    let fake = get(
        signed_in(),
        &format!("{MACHINES}?{COMPUTE}"),
        &json!({ "value": [own], "nextLink": second }),
    );
    let fake = fake.on(
        Method::Get,
        &second,
        (200, &json!({ "value": [other, far] }).to_string()),
    );
    let fake = get(
        fake,
        &format!("{MACHINES}?{COMPUTE}&statusOnly=true"),
        &states,
    );
    let filter = "tagName%20eq%20%27anima%27%20and%20tagValue%20eq%20%27device%27";
    let fake = get(
        fake,
        &format!("resourcegroups?{RESOURCES}&$filter={filter}"),
        groups,
    );
    addresses(fake)
}

#[tokio::test]
async fn cvm_033_the_list_has_the_servers_of_the_region_and_one_that_is_being_made() {
    let mut new = group("anima-web-1-ffff0000", "Succeeded");
    new["tags"]["anima-server"] = json!("web-2");
    let groups = json!({ "value": [group(OWN, "Succeeded"), new, group("anima-web-1-eeee0000", "Deleting")] });
    let servers = account(&listed(&groups)).servers().await.expect("servers");
    let ids: Vec<(&str, ServerState)> = servers
        .iter()
        .map(|one| (one.id.as_str(), one.state))
        .collect();
    assert_eq!(
        ids,
        [
            ("anima-web-1-ffff0000/web-2", ServerState::Starting),
            (OWN_ID, ServerState::Running),
            (OTHER_ID, ServerState::Running),
        ]
    );
    assert_eq!(servers[2].address.as_deref(), Some("203.0.113.9"));
}

#[tokio::test]
async fn cvm_030_the_token_goes_to_no_other_host() {
    let page = json!({ "value": [], "nextLink": "https://management.azure.com.evil.example/x" });
    let fake = get(signed_in(), &format!("{MACHINES}?{COMPUTE}"), &page);
    let answer = account(&fake).servers().await;
    assert_eq!(answer, Err(ProviderError::Unexpected));
    assert_eq!(after(&fake).len(), 1);
}

fn own_group(contents: &[&str]) -> Fake {
    let fake = get(signed_in(), &group_path(OWN), &group(OWN, "Succeeded"));
    let list: Vec<Value> = contents
        .iter()
        .map(|name| json!({ "name": name }))
        .collect();
    let path = format!("resourcegroups/{OWN}/resources?{RESOURCES}");
    get(fake, &path, &json!({ "value": list })).on(Method::Delete, &at(&group_path(OWN)), (202, ""))
}

#[tokio::test]
async fn cvm_030_a_delete_takes_the_group_and_never_a_thing_of_the_person() {
    let made = [
        "web-1",
        "WEB-1-disk",
        "web-1-nic",
        "web-1-ip",
        "web-1-nsg",
        "web-1-network",
        "web-1/AzureMonitor",
    ];
    let fake = own_group(&made);
    assert_eq!(account(&fake).delete(OWN_ID).await, Ok(()));
    fake.only(Method::Delete);
    let fake = own_group(&["web-1", "photos"]);
    let answer = account(&fake).delete(OWN_ID).await.expect_err("a refusal");
    assert!(answer.to_string().contains("(photos)"), "{answer}");
    assert!(after(&fake).iter().all(|one| one.method == Method::Get));
    let fake = signed_in().on(Method::Get, &at(&group_path(OWN)), (404, "{}"));
    assert_eq!(account(&fake).delete(OWN_ID).await, Ok(()));
}

#[tokio::test]
async fn cvm_033_a_delete_of_an_imported_server_takes_its_disk_and_never_a_later_server() {
    let path = machine_path("shop", "db");
    let view = format!("{path}&$expand=instanceView");
    let mut found = machine("shop", "db", &json!({}));
    let fake = get(signed_in(), &view, &found).on(Method::Patch, &at(&path), (200, "{}"));
    assert_eq!(
        account(&fake).delete(OTHER_ID).await,
        Err(ProviderError::Busy)
    );
    let change = fake.only(Method::Patch).json();
    assert_eq!(
        change["properties"]["storageProfile"]["osDisk"]["deleteOption"],
        "Delete"
    );
    found["properties"]["storageProfile"]["osDisk"]["deleteOption"] = json!("Delete");
    let fake = get(signed_in(), &view, &found).on(Method::Delete, &at(&path), (202, ""));
    assert_eq!(account(&fake).delete(OTHER_ID).await, Ok(()));
    fake.only(Method::Delete);
    // A server with the same name and a different number is not the one of the list.
    let fake = get(signed_in(), &view, &found);
    assert_eq!(account(&fake).delete("shop/db/22bb").await, Ok(()));
    assert_eq!(account(&fake).server("shop/db/22bb").await, Ok(None));
    assert!(after(&fake).iter().all(|one| one.method == Method::Get));
}
