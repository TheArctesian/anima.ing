use super::fake::{Fake, boot, credentials, order};
use crate::{Method, Provider, ProviderError, ServerAccount, ServerState, open};

const API: &str = "https://api.hetzner.cloud/v1";
const SERVER: &str = r#"{"id":42,"name":"web-1","status":"STATUS","server_type":{"name":"cpx22"},
    "location":{"name":"fsn1"},"public_net":{"ipv4":{"ip":"203.0.113.9"}}}"#;

fn account(fake: &Fake) -> Box<dyn ServerAccount + '_> {
    open(
        Provider::Hetzner,
        credentials(&[("token", "secret-token")]),
        fake,
    )
    .expect("an account")
}

fn get(fake: Fake, path: &str, answer: (u16, &str)) -> Fake {
    fake.on(Method::Get, &format!("{API}/{path}"), answer)
}

#[tokio::test]
async fn cvm_030_the_offer_has_only_what_can_be_made_with_the_programs_of_anima() {
    let price = |place| {
        format!(
            r#"{{"location":"{place}","price_hourly":{{"net":"0.0120"}},"price_monthly":{{"net":"7.49"}}}}"#
        )
    };
    let kind = |name: &str, arch: &str, places: &str| {
        format!(
            r#"{{"name":"{name}","description":"{name}","cores":2,"memory":4.0,"disk":80,"architecture":"{arch}",
            "prices":[{},{}],"locations":{places}}}"#,
            price("fsn1"),
            price("hel1")
        )
    };
    let types = format!(
        r#"{{"server_types":[{},{},{}],"meta":{{"pagination":{{"next_page":null}}}}}}"#,
        kind(
            "cpx22",
            "x86",
            r#"[{"name":"fsn1","deprecation":null},{"name":"hel1","deprecation":{"announced":"x"}}]"#
        ),
        kind("cax11", "arm", "[]"),
        kind("cx11", "x86", r#"[{"name":"nbg1","deprecation":null}]"#),
    );
    let fake = get(
        Fake::default(),
        "locations?per_page=50&page=1",
        (
            200,
            r#"{"locations":[{"name":"fsn1","city":"Falkenstein"}]}"#,
        ),
    );
    let fake = get(fake, "server_types?per_page=50&page=1", (200, &types));
    let fake = get(
        fake,
        "images?type=system&status=available&architecture=x86&per_page=50&page=1",
        (
            200,
            r#"{"images":[
            {"name":"ubuntu-24.04","description":"Ubuntu 24.04","os_flavor":"ubuntu","architecture":"x86"},
            {"name":"rocky-9","description":"Rocky","os_flavor":"rocky","architecture":"x86"}]}"#,
        ),
    );
    let fake = get(
        fake,
        "ssh_keys?per_page=50&page=1",
        (200, r#"{"ssh_keys":[{"id":7,"name":"laptop"}]}"#),
    );
    let offer = account(&fake).offer().await.expect("an offer");
    assert_eq!(offer.types.len(), 1);
    assert_eq!(offer.types[0].id, "cpx22");
    assert_eq!(offer.types[0].memory_mb, 4096);
    assert_eq!(offer.types[0].prices.len(), 1);
    assert_eq!(offer.types[0].prices[0].monthly, Some(7.49));
    assert_eq!(offer.images.len(), 1);
    assert_eq!(offer.ssh_keys[0].id, "7");
}

#[tokio::test]
async fn cvm_030_an_order_has_the_first_boot_and_the_token_only_in_its_header() {
    let made = format!(r#"{{"server":{SERVER}}}"#).replace("STATUS", "initializing");
    let fake = Fake::default().on(Method::Post, &format!("{API}/servers"), (201, &made));
    let started = account(&fake)
        .create(&order("fsn1", "cpx22", "ubuntu-24.04"), &boot())
        .await
        .expect("an order");
    assert_eq!(started.id, "42");
    let asked = fake.only(Method::Post);
    let body = asked.json();
    assert_eq!(body["user_data"], boot().user_data.as_str());
    assert_eq!(body["ssh_keys"][0], 7);
    assert_eq!(asked.header("authorization"), "Bearer secret-token");
    assert!(!asked.url.contains("secret-token") && !asked.body.contains("secret-token"));
}

#[tokio::test]
async fn cvm_030_an_order_with_no_answer_is_not_sent_again() {
    let fake = Fake::default();
    let answer = account(&fake)
        .create(&order("fsn1", "cpx22", "ubuntu-24.04"), &boot())
        .await;
    assert_eq!(answer, Err(ProviderError::Unavailable));
    assert_eq!(fake.asked().len(), 1);
}

#[tokio::test]
async fn cvm_030_a_server_is_read_and_a_deleted_one_is_none() {
    let one = format!(r#"{{"server":{SERVER}}}"#).replace("STATUS", "running");
    let fake = get(Fake::default(), "servers/42", (200, &one));
    let fake = get(fake, "servers/43", (404, r#"{"error":{"message":"gone"}}"#));
    let account = account(&fake);
    let server = account.server("42").await.expect("an answer").expect("one");
    assert_eq!(server.state, ServerState::Running);
    assert_eq!(server.address.as_deref(), Some("203.0.113.9"));
    assert_eq!(account.server("43").await, Ok(None));
}

#[tokio::test]
async fn cvm_030_a_delete_of_a_server_that_is_gone_is_done_and_a_strange_id_is_not_sent() {
    let fake = Fake::default().on(Method::Delete, &format!("{API}/servers/42"), (404, "{}"));
    let account = account(&fake);
    assert_eq!(account.delete("42").await, Ok(()));
    let refused = account.delete("../volumes/1").await;
    assert_eq!(refused, Err(ProviderError::NotFound));
    assert_eq!(fake.asked().len(), 1);
}

#[tokio::test]
async fn cvm_030_a_refused_token_is_a_sign_in_error() {
    let refusal = r#"{"error":{"code":"unauthorized","message":"unable to authenticate"}}"#;
    let fake = get(Fake::default(), "servers?per_page=1", (401, refusal));
    let answer = account(&fake).connect().await.err();
    assert_eq!(answer, Some(ProviderError::SignIn));
}
