use base64::{Engine as _, engine::general_purpose::STANDARD};

use super::fake::{Fake, boot, credentials, order};
use crate::{Method, Provider, ProviderError, ServerAccount, ServerState, open};

const API: &str = "https://api.vultr.com/v2";
const ID: &str = "4f0f12e5-1f84-404f-aa84-85f431ea5ec2";
const LAST: &str = r#""meta":{"total":1,"links":{"next":"","prev":""}}"#;

fn account(fake: &Fake) -> Box<dyn ServerAccount + '_> {
    open(
        Provider::Vultr,
        credentials(&[("api_key", "secret-key")]),
        fake,
    )
    .expect("an account")
}

fn get(fake: Fake, path: &str, answer: (u16, &str)) -> Fake {
    fake.on(Method::Get, &format!("{API}/{path}"), answer)
}

/// `states` are the status, the server status and the power status.
fn instance(states: [&str; 3], address: &str) -> String {
    let [subscription, system, power] = states;
    format!(
        r#"{{"id":"{ID}","label":"web-1","hostname":"web-1","region":"ewr","plan":"vc2-1c-1gb",
        "main_ip":"{address}","status":"{subscription}","server_status":"{system}","power_status":"{power}"}}"#
    )
}

fn plan(id: &str, kind: &str, more: &str) -> String {
    format!(
        r#"{{"id":"{id}","type":"{kind}","vcpu_count":1,"ram":1024,"disk":25,"monthly_cost":5,
        "hourly_cost":0.007,{more}}}"#
    )
}

fn usual(places: &str) -> String {
    format!(
        r#""locations":{places},"storage_type":"local_storage","deploy_ondemand":true,
        "gpu_brand":"none","location_cost":{{"sao":{{"monthly_cost":7.5,"hourly_cost":0.01}}}}"#
    )
}

/// One plan that is sold, and one for each reason to leave a plan out.
fn plans() -> String {
    let sold = usual(r#"["ewr","sao"]"#);
    [
        plan("vc2-1c-1gb", "vc2", &sold),
        plan("vc2-gone", "vc2", &usual("[]")),
        plan(
            "vc2-stopped",
            "vc2",
            &sold.replace("ondemand\":true", "ondemand\":false"),
        ),
        plan("vc2-1c-0.5gb-v6", "vc2", &sold),
        plan("vcg-l40s", "vcg", &sold.replace("none", "NVIDIA")),
        plan("vdm-metal", "vdm", &sold),
        plan(
            "vx1-g-2c-8g",
            "vx1",
            &sold.replace("local_storage", "block_storage"),
        ),
    ]
    .join(",")
}

#[tokio::test]
async fn cvm_030_the_offer_has_only_what_can_be_made_now() {
    let plans = plans();
    let fake = get(
        Fake::default(),
        "regions?per_page=100",
        (
            200,
            &format!(
                r#"{{"regions":[{{"id":"ewr","city":"New Jersey"}},{{"id":"sao","city":"São Paulo"}}],{LAST}}}"#
            ),
        ),
    );
    let fake = get(
        fake,
        "plans?per_page=100",
        (200, &format!(r#"{{"plans":[{plans}],{LAST}}}"#)),
    );
    let fake = get(
        fake,
        "os?per_page=100",
        (
            200,
            &format!(
                r#"{{"os":[
                {{"id":2284,"name":"Ubuntu 24.04 LTS x64","arch":"x64","family":"ubuntu"}},
                {{"id":9,"name":"Debian i386","arch":"i386","family":"debian"}},
                {{"id":159,"name":"Custom","arch":"x64","family":"iso"}}],{LAST}}}"#
            ),
        ),
    );
    let fake = get(
        fake,
        "ssh-keys?per_page=100",
        (
            200,
            &format!(r#"{{"ssh_keys":[{{"id":"key-7","name":"laptop"}}],{LAST}}}"#),
        ),
    );
    let offer = account(&fake).offer().await.expect("an offer");
    let types: Vec<&str> = offer.types.iter().map(|one| one.id.as_str()).collect();
    assert_eq!(types, ["vc2-1c-1gb"]);
    let prices = &offer.types[0].prices;
    assert_eq!(
        (prices[0].hourly, prices[0].monthly),
        (Some(0.007), Some(5.0))
    );
    assert_eq!(
        (prices[1].hourly, prices[1].monthly),
        (Some(0.01), Some(7.5))
    );
    assert_eq!(offer.images.len(), 1);
    assert_eq!(offer.images[0].id, "2284");
    assert_eq!(offer.ssh_keys[0].id, "key-7");
}

#[tokio::test]
async fn cvm_030_an_order_has_the_first_boot_and_the_key_only_in_its_header() {
    let made = instance(["pending", "none", "running"], "0.0.0.0");
    let fake = Fake::default().on(
        Method::Post,
        &format!("{API}/instances"),
        (202, &format!(r#"{{"instance":{made}}}"#)),
    );
    let started = account(&fake)
        .create(&order("ewr", "vc2-1c-1gb", "2284"), &boot())
        .await
        .expect("an order");
    assert_eq!(started.id, ID);
    let asked = fake.only(Method::Post);
    let body = asked.json();
    assert_eq!(body["hostname"], "web-1");
    assert_eq!(body["region"], "ewr");
    assert_eq!(body["plan"], "vc2-1c-1gb");
    assert_eq!(body["os_id"], 2284);
    assert_eq!(body["sshkey_id"][0], "7");
    assert_eq!(body["tags"][0], "anima");
    let user_data = STANDARD.decode(body["user_data"].as_str().expect("user data"));
    assert_eq!(user_data, Ok(boot().user_data.as_bytes().to_vec()));
    assert_eq!(asked.header("authorization"), "Bearer secret-key");
    assert!(!asked.url.contains("secret-key") && !asked.body.contains("secret-key"));
}

#[tokio::test]
async fn cvm_030_a_server_runs_only_when_its_system_is_installed() {
    for (states, state) in [
        (["pending", "none", "running"], ServerState::Starting),
        (
            ["active", "installingbooting", "running"],
            ServerState::Starting,
        ),
        (["active", "locked", "running"], ServerState::Other),
        (["active", "ok", "stopped"], ServerState::Off),
        (["active", "ok", "running"], ServerState::Running),
        (["suspended", "ok", "running"], ServerState::Other),
    ] {
        let one = format!(r#"{{"instance":{}}}"#, instance(states, "203.0.113.9"));
        let fake = get(Fake::default(), &format!("instances/{ID}"), (200, &one));
        let server = account(&fake).server(ID).await.expect("an answer");
        assert_eq!(server.expect("one").state, state, "{states:?}");
    }
}

#[tokio::test]
async fn cvm_030_the_servers_of_each_page_are_read_with_the_cursor() {
    let page = |address: &str, next: &str| {
        let one = instance(["active", "ok", "running"], address);
        format!(r#"{{"instances":[{one}],"meta":{{"total":2,"links":{{"next":"{next}"}}}}}}"#)
    };
    let fake = get(
        Fake::default(),
        "instances?per_page=100",
        (200, &page("0.0.0.0", "bmV4dA+&=")),
    );
    let fake = get(
        fake,
        "instances?per_page=100&cursor=bmV4dA%2B%26%3D",
        (200, &page("203.0.113.9", "")),
    );
    let servers = account(&fake).servers().await.expect("the servers");
    let addresses: Vec<Option<&str>> = (servers.iter())
        .map(|server| server.address.as_deref())
        .collect();
    assert_eq!(addresses, [None, Some("203.0.113.9")]);
}

#[tokio::test]
async fn cvm_030_a_server_that_is_gone_is_none_and_its_delete_is_done() {
    let gone = (404, r#"{"error":"Invalid instance","status":404}"#);
    let path = format!("instances/{ID}");
    let fake = get(Fake::default(), &path, gone).on(Method::Delete, &format!("{API}/{path}"), gone);
    let account = account(&fake);
    assert_eq!(account.server(ID).await, Ok(None));
    assert_eq!(account.delete(ID).await, Ok(()));
    let refused = account.delete("../blocks/1").await;
    assert_eq!(refused, Err(ProviderError::NotFound));
    assert_eq!(fake.asked().len(), 2);
}

#[tokio::test]
async fn cvm_030_an_account_has_its_name_when_the_key_can_read_it() {
    let instances = format!(r#"{{"instances":[],{LAST}}}"#);
    for (answer, label) in [
        (
            (200, r#"{"account":{"name":"Example Ltd"}}"#),
            "Example Ltd",
        ),
        ((403, r#"{"error":"no"}"#), "Vultr"),
    ] {
        let fake = get(Fake::default(), "instances?per_page=1", (200, &instances));
        let fake = get(fake, "account", answer);
        let connected = account(&fake).connect().await;
        assert_eq!(connected.map(|one| one.label), Ok(label.to_owned()));
    }
}

#[tokio::test]
async fn cvm_030_a_refused_key_is_a_sign_in_error() {
    let refusal = r#"{"error":"Invalid API token.","status":401}"#;
    let fake = get(Fake::default(), "instances?per_page=1", (401, refusal));
    let answer = account(&fake).connect().await.err();
    assert_eq!(answer, Some(ProviderError::SignIn));
}
