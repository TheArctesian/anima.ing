use serde_json::json;

use super::{
    COMPUTE, OWN, OWN_ID, account, addresses, after, at, deployment_path, get, group_path, machine,
    machine_path, signed_in, tags,
};
use crate::{
    Followed, Method, Order, ProviderError,
    tests::fake::{boot, order},
};

fn small() -> Order {
    let mut order = order("westeurope", "Standard_B2s", "ubuntu-24_04-lts");
    order.ssh_keys.clear();
    order
}

/// The group of an order follows from its user data, so a first try with no answer says its name.
async fn group_of_order() -> String {
    let fake = signed_in();
    let answer = account(&fake).create(&small(), &boot()).await;
    assert_eq!(answer, Err(ProviderError::Unavailable));
    let url = after(&fake)[0].url.clone();
    let rest = url.split("resourcegroups/").nth(1).expect("a group");
    rest.split('?').next().expect("a name").to_owned()
}

#[tokio::test]
async fn cvm_030_an_order_makes_one_group_with_everything_and_the_code_is_a_secure_value() {
    let group = group_of_order().await;
    assert!(group.starts_with("anima-web-1-"));
    let fake = signed_in()
        .on(Method::Put, &at(&group_path(&group)), (201, "{}"))
        .on(Method::Put, &at(&deployment_path(&group)), (201, "{}"));
    let started = account(&fake)
        .create(&small(), &boot())
        .await
        .expect("made");
    assert_eq!(started.id, format!("{group}/web-1"));
    let asked = after(&fake);
    assert_eq!(asked[0].json()["tags"]["anima-group"], group.as_str());
    let body = asked[1].json();
    let template = &body["properties"]["template"];
    assert_eq!(template["parameters"]["userData"]["type"], "secureString");
    let resources = template["resources"].as_array().expect("a list");
    assert_eq!(resources.len(), 5);
    let machine = resources.last().expect("a server");
    assert_eq!(
        machine["properties"]["osProfile"]["customData"],
        "[parameters('userData')]"
    );
    assert_eq!(
        machine["properties"]["storageProfile"]["osDisk"]["deleteOption"],
        "Delete"
    );
    // With no key of the person, nobody has the key and nothing is open.
    assert_eq!(resources[0]["properties"]["securityRules"], json!([]));
    let key = body["properties"]["parameters"]["publicKey"]["value"].as_str();
    assert!(key.is_some_and(|key| key.starts_with("ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAI")));
}

#[tokio::test]
async fn cvm_030_an_order_with_a_key_of_the_person_opens_ssh() {
    let group = group_of_order().await;
    let key =
        format!("resourceGroups/KEYS/providers/Microsoft.Compute/sshPublicKeys/laptop?{COMPUTE}");
    let fake = get(
        signed_in(),
        &key,
        &json!({ "properties": { "publicKey": "ssh-rsa AAAA me\r\n" } }),
    )
    .on(Method::Put, &at(&group_path(&group)), (201, "{}"))
    .on(Method::Put, &at(&deployment_path(&group)), (201, "{}"));
    let mut order = small();
    order.ssh_keys = vec!["KEYS/laptop".to_owned()];
    account(&fake).create(&order, &boot()).await.expect("made");
    let body = after(&fake).pop().expect("an order").json();
    assert_eq!(
        body["properties"]["parameters"]["publicKey"]["value"],
        "ssh-rsa AAAA me"
    );
    let rules = &body["properties"]["template"]["resources"][0]["properties"]["securityRules"];
    assert_eq!(rules[0]["properties"]["destinationPortRange"], "22");
}

#[tokio::test]
async fn cvm_030_a_refused_order_leaves_no_group_and_one_with_no_answer_is_not_sent_again() {
    let group = group_of_order().await;
    let made = || signed_in().on(Method::Put, &at(&group_path(&group)), (201, "{}"));
    let refusal = (
        400,
        r#"{"error":{"code":"InvalidTemplateDeployment","message":"No quota."}}"#,
    );
    let fake = made()
        .on(Method::Put, &at(&deployment_path(&group)), refusal)
        .on(Method::Delete, &at(&group_path(&group)), (202, ""));
    let answer = account(&fake).create(&small(), &boot()).await;
    assert_eq!(answer, Err(ProviderError::Refused("No quota.".to_owned())));
    fake.only(Method::Delete);
    let fake = made();
    let answer = account(&fake).create(&small(), &boot()).await;
    assert_eq!(answer, Err(ProviderError::Unavailable));
    assert_eq!(after(&fake).len(), 2);
}

#[tokio::test]
async fn cvm_030_a_failed_deployment_says_its_first_cause_and_leaves_nothing() {
    let path = deployment_path(OWN);
    let outcome = |state: &str| {
        json!({ "properties": { "provisioningState": state, "error": {
        "message": "At least one operation failed.", "details": [{ "message": "The size is sold out.", "details": [] }] } } })
    };
    let fake = get(signed_in(), &path, &outcome("Running"));
    let followed = account(&fake).follow(OWN_ID, "").await;
    assert_eq!(followed, Ok(Followed::Wait(String::new())));
    let fake = get(signed_in(), &path, &outcome("Failed"));
    let fake = fake.on(Method::Delete, &at(&group_path(OWN)), (202, ""));
    let followed = account(&fake).follow(OWN_ID, "").await;
    assert_eq!(
        followed,
        Err(ProviderError::Refused("The size is sold out.".to_owned()))
    );
    fake.only(Method::Delete);
}

#[tokio::test]
async fn cvm_030_a_deployed_server_runs() {
    let done = json!({ "properties": { "provisioningState": "Succeeded" } });
    let fake = get(signed_in(), &deployment_path(OWN), &done);
    let view = format!("{}&$expand=instanceView", machine_path(OWN, "web-1"));
    let fake = addresses(get(fake, &view, &machine(OWN, "web-1", &tags(OWN))));
    let followed = account(&fake).follow(OWN_ID, "").await;
    assert_eq!(followed, Ok(Followed::Running));
}
