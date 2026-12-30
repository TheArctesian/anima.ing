use super::fake::{Fake, boot, credentials, order};
use crate::{Method, Provider, ProviderError, ServerAccount, ServerState, open};

const API: &str = "https://eu.api.ovh.com/1.0";
/// 100 seconds after the clock of the fake.
const THEIR_TIME: &str = "1798018300";
const FLAVORS: &str = r#"[
    {"id":"f-gra","name":"b3-8","region":"GRA11","vcpus":2,"ram":8,"disk":50,"osType":"linux",
     "available":true,"planCodes":{"hourly":"b3-8.consumption"}},
    {"id":"f-par","name":"b3-8","region":"EU-WEST-PAR","vcpus":2,"ram":8,"disk":50,"osType":"linux",
     "available":true,"planCodes":{"hourly":"b3-8.consumption.3AZ"}},
    {"id":"f-old","name":"d2-2","region":"GRA11","vcpus":1,"ram":2000,"disk":25,"osType":"linux",
     "available":true,"planCodes":null},
    {"id":"f-gone","name":"c3-4","region":"GRA11","vcpus":2,"ram":4,"disk":50,"osType":"linux",
     "available":false,"planCodes":null},
    {"id":"f-gpu","name":"l4-90","region":"GRA11","vcpus":22,"ram":90,"disk":400,"osType":"linux",
     "available":true,"planCodes":null},
    {"id":"f-metal","name":"bm-s1","region":"GRA11","vcpus":8,"ram":32,"disk":960,"osType":"linux",
     "available":true,"planCodes":null},
    {"id":"f-win","name":"win-b2-7","region":"GRA11","vcpus":2,"ram":7,"disk":50,"osType":"windows",
     "available":true,"planCodes":null}]"#;

fn account<'a>(fake: &'a Fake, project: &str) -> Box<dyn ServerAccount + 'a> {
    let values = [
        ("endpoint", "ovh-eu"),
        ("application_key", "app-key"),
        ("application_secret", "app-secret"),
        ("consumer_key", "consumer-key"),
        ("project", project),
    ];
    open(Provider::Ovhcloud, credentials(&values), fake).expect("an account")
}

fn get(fake: Fake, path: &str, answer: (u16, &str)) -> Fake {
    fake.on(Method::Get, &format!("{API}/{path}"), answer)
}

fn fake() -> Fake {
    get(Fake::default(), "auth/time", (200, THEIR_TIME))
}

fn image(id: &str, name: &str, region: &str, flavor_type: &str) -> String {
    format!(
        r#"{{"id":"{id}","name":"{name}","region":"{region}","status":"active",
        "visibility":"public","flavorType":{flavor_type}}}"#
    )
}

#[tokio::test]
async fn cvm_030_a_call_is_signed_with_the_time_of_ovhcloud_and_the_secret_is_not_sent() {
    let fake = get(fake(), "cloud/project/p1/instance", (200, "[]"));
    let account = account(&fake, "p1");
    account.servers().await.expect("a list");
    account.servers().await.expect("a list");
    let asked = fake.asked();
    assert_eq!(asked.len(), 3, "the time is asked once");
    assert_eq!(asked[1].header("x-ovh-application"), "app-key");
    assert_eq!(asked[1].header("x-ovh-consumer"), "consumer-key");
    assert_eq!(asked[1].header("x-ovh-timestamp"), THEIR_TIME);
    // printf '%s' 'app-secret+consumer-key+GET+<url>++1798018300' | shasum
    assert_eq!(
        asked[1].header("x-ovh-signature"),
        "$1$51a3c306565d136c2a24ce5d388a21bab67c11e1"
    );
    assert!(!format!("{asked:?}").contains("app-secret"));
}

#[tokio::test]
async fn cvm_030_the_only_project_is_settled_and_a_deleted_one_does_not_count() {
    let fake = get(fake(), "cloud/project", (200, r#"["p0","p1"]"#));
    let gone = r#"{"project_id":"p0","description":"Old","status":"deleted"}"#;
    let fake = get(fake, "cloud/project/p0", (200, gone));
    let used = r#"{"project_id":"p1","description":"Shop","status":"ok"}"#;
    let fake = get(fake, "cloud/project/p1", (200, used));
    let connected = account(&fake, "").connect().await.expect("connected");
    assert_eq!(connected.label, "Shop");
    assert_eq!(connected.credentials.get("project"), Some("p1"));
    assert_eq!(
        connected.credentials.get("consumer_key"),
        Some("consumer-key")
    );
}

#[tokio::test]
async fn cvm_030_with_more_projects_the_person_is_asked_for_one_of_them() {
    let fake = get(fake(), "cloud/project", (200, r#"["p1","p2"]"#));
    let one = r#"{"project_id":"p1","description":"Shop","status":"ok"}"#;
    let fake = get(fake, "cloud/project/p1", (200, one));
    let two = r#"{"project_id":"p2","description":null,"status":"ok"}"#;
    let fake = get(fake, "cloud/project/p2", (200, two));
    let refused = account(&fake, "").connect().await.err().expect("a refusal");
    let text = refused.to_string();
    assert!(text.contains("project ID"), "{text}");
    assert!(text.contains("p1 (Shop)") && text.contains("p2"), "{text}");
}

#[tokio::test]
async fn cvm_030_the_offer_joins_the_regions_by_name() {
    let images = format!(
        "[{},{},{},{},{}]",
        image("i1", "Ubuntu 24.04", "GRA11", "null"),
        image("i2", "Ubuntu 24.04", "EU-WEST-PAR", "null"),
        image("i3", "Debian 12", "GRA11", "null"),
        image("i4", "Debian 12 - Docker", "GRA11", "null"),
        image("i5", "Ubuntu 22.04", "GRA11", r#""gpu""#),
    );
    let fake = get(fake(), "cloud/project/p1/flavor", (200, FLAVORS));
    let fake = get(fake, "cloud/project/p1/image?osType=linux", (200, &images));
    let keys = r#"[{"id":"k1","name":"laptop","publicKey":"ssh-ed25519 x","regions":[]}]"#;
    let fake = get(fake, "cloud/project/p1/sshkey", (200, keys));
    let fake = get(fake, "me", (200, r#"{"ovhSubsidiary":"DE"}"#));
    let prices = r#"{"locale":{"currencyCode":"EUR"},"addons":[{"planCode":"b3-8.consumption",
        "pricings":[{"price":5120000,"intervalUnit":"hour"}]}]}"#;
    let catalogue = "order/catalog/public/cloud?ovhSubsidiary=DE";
    let fake = get(fake, catalogue, (200, prices));
    let offer = account(&fake, "p1").offer().await.expect("an offer");

    let types: Vec<&str> = offer.types.iter().map(|one| one.id.as_str()).collect();
    assert_eq!(types, ["d2-2", "b3-8"]);
    assert_eq!(offer.types[0].memory_mb, 2000);
    assert_eq!(offer.types[1].memory_mb, 8192);
    let sold = &offer.types[1].prices;
    assert_eq!(sold[0].location, "GRA11");
    assert_eq!(sold[0].hourly, Some(0.0512));
    assert_eq!(
        (sold[1].location.as_str(), sold[1].hourly),
        ("EU-WEST-PAR", None)
    );
    assert_eq!(offer.currency, "EUR");
    assert_eq!(offer.locations[0].name, "Paris (EU-WEST-PAR)");
    let images: Vec<(&str, Option<&str>)> = (offer.images.iter())
        .map(|one| (one.id.as_str(), one.location.as_deref()))
        .collect();
    assert_eq!(
        images,
        [("Debian 12", Some("GRA11")), ("Ubuntu 24.04", None)]
    );
    let asked = fake.asked();
    let open = asked.iter().find(|one| one.url.ends_with("=DE"));
    let headers = &open.expect("the catalogue").headers;
    assert!(headers.iter().all(|(name, _)| !name.starts_with("x-ovh")));
}

#[tokio::test]
async fn cvm_031_an_account_that_cannot_be_read_now_gets_no_prices_of_another_country() {
    let fake = get(fake(), "cloud/project/p1/flavor", (200, FLAVORS));
    let fake = get(fake, "cloud/project/p1/image?osType=linux", (200, "[]"));
    let fake = get(fake, "cloud/project/p1/sshkey", (200, "[]"));
    let fake = get(fake, "me", (503, "{}"));
    let french = r#"{"locale":{"currencyCode":"EUR"},"addons":[]}"#;
    let catalogue = "order/catalog/public/cloud?ovhSubsidiary=FR";
    let fake = get(fake, catalogue, (200, french));
    let offer = account(&fake, "p1").offer().await.expect("an offer");
    assert_eq!(offer.currency, "");
    assert_eq!(offer.types.len(), 2);
}

#[tokio::test]
async fn cvm_030_an_order_has_the_identifiers_of_its_own_region() {
    let images = format!(
        "[{},{}]",
        image("i-gra", "Ubuntu 24.04", "GRA11", "null"),
        image("i-par", "Ubuntu 24.04", "EU-WEST-PAR", "null"),
    );
    let project = "cloud/project/p1";
    let flavors = format!("{project}/flavor?region=EU-WEST-PAR");
    let fake = get(fake(), &flavors, (200, FLAVORS));
    let path = format!("{project}/image?osType=linux&region=EU-WEST-PAR");
    let fake = get(fake, &path, (200, &images));
    let made = r#"{"id":"s1","name":"web-1","region":"EU-WEST-PAR","status":"BUILD"}"#;
    let fake = fake.on(
        Method::Post,
        &format!("{API}/{project}/instance"),
        (200, made),
    );
    let started = account(&fake, "p1")
        .create(&order("EU-WEST-PAR", "b3-8", "Ubuntu 24.04"), &boot())
        .await
        .expect("an order");
    assert_eq!(started.id, "s1");
    let asked = fake.only(Method::Post);
    let body = asked.json();
    assert_eq!(body["flavorId"], "f-par");
    assert_eq!(body["imageId"], "i-par");
    assert_eq!(body["region"], "EU-WEST-PAR");
    assert_eq!(body["monthlyBilling"], false);
    assert_eq!(body["sshKeyId"], "7");
    assert_eq!(body["userData"], boot().user_data.as_str());
}

#[tokio::test]
async fn cvm_030_an_order_that_the_region_cannot_make_is_not_sent() {
    let fake = get(
        fake(),
        "cloud/project/p1/flavor?region=GRA11",
        (200, FLAVORS),
    );
    let account = account(&fake, "p1");
    let mut wanted = order("GRA11", "c3-4", "Ubuntu 24.04");
    let refused = account.create(&wanted, &boot()).await;
    assert!(matches!(refused, Err(ProviderError::Refused(_))));
    wanted.ssh_keys.push("8".to_owned());
    let refused = account.create(&wanted, &boot()).await;
    assert!(refused.is_err_and(|error| error.to_string().contains("one SSH key")));
    assert!(fake.asked().iter().all(|one| one.method == Method::Get));
}

#[tokio::test]
async fn cvm_030_an_instance_is_read_and_a_deleted_one_is_none() {
    let one = |status: &str| {
        format!(
            r#"{{"id":"s1","name":"web-1","region":"GRA11","status":"{status}",
            "flavorId":"f-gra","ipAddresses":[
            {{"ip":"10.0.0.2","type":"private","version":4}},
            {{"ip":"2001:db8::1","type":"public","version":6}},
            {{"ip":"203.0.113.9","type":"public","version":4}}]}}"#
        )
    };
    let list = format!("[{},{}]", one("ACTIVE"), one("DELETED"));
    let fake = get(fake(), "cloud/project/p1/instance", (200, &list));
    let fake = get(fake, "cloud/project/p1/flavor", (200, FLAVORS));
    let path = "cloud/project/p1/instance/s1";
    let fake = get(fake, path, (200, &one("DELETED")));
    let fake = fake.on(Method::Delete, &format!("{API}/{path}"), (404, "{}"));
    let account = account(&fake, "p1");
    let servers = account.servers().await.expect("a list");
    assert_eq!(servers.len(), 1);
    assert_eq!(servers[0].state, ServerState::Running);
    assert_eq!(servers[0].server_type, "b3-8");
    assert_eq!(servers[0].address.as_deref(), Some("203.0.113.9"));
    assert_eq!(account.server("s1").await, Ok(None));
    assert_eq!(account.delete("s1").await, Ok(()));
}

#[tokio::test]
async fn cvm_030_a_refused_key_is_a_sign_in_error_and_a_missing_right_is_not() {
    let answer = |code: &str| format!(r#"{{"errorCode":"{code}","message":"This call"}}"#);
    let path = "cloud/project/p1/instance";
    let key = get(fake(), path, (403, &answer("INVALID_CREDENTIAL")));
    let refused = account(&key, "p1").servers().await;
    assert_eq!(refused, Err(ProviderError::SignIn));
    let right = get(fake(), path, (403, &answer("NOT_GRANTED_CALL")));
    let refused = account(&right, "p1").servers().await;
    assert_eq!(refused, Err(ProviderError::NotAllowed("This call".into())));
}
