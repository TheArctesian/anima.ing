use super::fake::{Fake, boot, credentials, order};
use crate::{Followed, Method, Provider, ProviderError, ServerAccount, ServerState, open};

const API: &str = "https://api.digitalocean.com/v2";
const DROPLET: &str = r#"{"id":42,"name":"web-1","status":"STATUS","size_slug":"s-1vcpu-1gb",
    "region":{"slug":"fra1","name":"Frankfurt 1"},"networks":{"v4":[
    {"ip_address":"10.114.0.2","type":"private"},{"ip_address":"203.0.113.9","type":"public"}],"v6":[]}}"#;

fn account(fake: &Fake) -> Box<dyn ServerAccount + '_> {
    open(
        Provider::DigitalOcean,
        credentials(&[("token", "secret-token")]),
        fake,
    )
    .expect("an account")
}

fn get(fake: Fake, path: &str, answer: (u16, &str)) -> Fake {
    fake.on(Method::Get, &format!("{API}/{path}"), answer)
}

fn droplet(status: &str) -> String {
    format!(r#"{{"droplet":{DROPLET},"links":{{"actions":[]}}}}"#).replace("STATUS", status)
}

fn size(slug: &str, regions: &str, more: &str) -> String {
    format!(
        r#"{{"slug":"{slug}","description":"Basic","memory":1024,"vcpus":1,"disk":25,"transfer":1.0,
        "price_monthly":6.0,"price_hourly":0.00893,"regions":{regions},{more}}}"#
    )
}

#[tokio::test]
async fn cvm_030_the_offer_has_only_what_can_be_made_now() {
    let sizes = format!(
        r#"{{"sizes":[{},{},{},{}],"links":{{}}}}"#,
        size("s-1vcpu-1gb", r#"["fra1","nyc2"]"#, r#""available":true"#),
        size("s-old", r#"["fra1"]"#, r#""available":false"#),
        size("s-closed", r#"["nyc2"]"#, r#""available":true"#),
        size(
            "h100",
            r#"["fra1"]"#,
            r#""available":true,"gpu_info":{"count":1}"#
        ),
    );
    let fake = get(
        Fake::default(),
        "regions?per_page=200&page=1",
        (
            200,
            r#"{"regions":[{"slug":"fra1","name":"Frankfurt 1","available":true},
            {"slug":"nyc2","name":"New York 2","available":false}],"links":{}}"#,
        ),
    );
    let fake = get(fake, "sizes?per_page=200&page=1", (200, &sizes));
    let fake = get(
        fake,
        "images?type=distribution&per_page=200&page=1",
        (
            200,
            r#"{"images":[
            {"slug":"ubuntu-24-04-x64","name":"24.04 (LTS) x64","distribution":"Ubuntu","status":"available"},
            {"slug":"debian-11-x64","name":"11 x64","distribution":"Debian","status":"retired"},
            {"slug":"gpu-h100x1-base","name":"AI/ML Ready","distribution":"Ubuntu","status":"available"},
            {"slug":null,"name":"mine","distribution":"Ubuntu","status":"available"},
            {"slug":"fedora-42-x64","name":"42 x64","distribution":"Fedora","status":"available"}]}"#,
        ),
    );
    let fake = get(
        fake,
        "account/keys?per_page=200&page=1",
        (200, r#"{"ssh_keys":[{"id":7,"name":"laptop"}]}"#),
    );
    let offer = account(&fake).offer().await.expect("an offer");
    assert_eq!(offer.currency, "USD");
    assert_eq!(offer.locations.len(), 1);
    assert_eq!(offer.types.len(), 1);
    assert_eq!(offer.types[0].id, "s-1vcpu-1gb");
    assert_eq!(offer.types[0].prices.len(), 1);
    assert_eq!(offer.types[0].prices[0].location, "fra1");
    assert_eq!(offer.types[0].prices[0].monthly, Some(6.0));
    assert_eq!(offer.images.len(), 1);
    assert_eq!(offer.images[0].id, "ubuntu-24-04-x64");
    assert_eq!(offer.images[0].name, "Ubuntu 24.04 (LTS) x64");
    assert_eq!(offer.ssh_keys[0].id, "7");
}

#[tokio::test]
async fn cvm_030_an_order_has_the_first_boot_and_the_token_only_in_its_header() {
    let fake = Fake::default().on(
        Method::Post,
        &format!("{API}/droplets"),
        (202, &droplet("new")),
    );
    let started = account(&fake)
        .create(&order("fra1", "s-1vcpu-1gb", "ubuntu-24-04-x64"), &boot())
        .await
        .expect("an order");
    assert_eq!(started.id, "42");
    let asked = fake.only(Method::Post);
    let body = asked.json();
    assert_eq!(body["name"], "web-1");
    assert_eq!(body["region"], "fra1");
    assert_eq!(body["size"], "s-1vcpu-1gb");
    assert_eq!(body["image"], "ubuntu-24-04-x64");
    assert_eq!(body["user_data"], boot().user_data.as_str());
    assert_eq!(body["ssh_keys"][0], 7);
    assert_eq!(asked.header("authorization"), "Bearer secret-token");
    assert!(!asked.url.contains("secret-token") && !asked.body.contains("secret-token"));
}

#[tokio::test]
async fn cvm_030_a_new_server_is_followed_until_it_is_active() {
    let fake = get(Fake::default(), "droplets/42", (200, &droplet("new")));
    let fake = get(fake, "droplets/42", (200, &droplet("active")));
    let account = account(&fake);
    let first = account.follow("42", "").await;
    assert_eq!(first, Ok(Followed::Wait(String::new())));
    assert_eq!(account.follow("42", "").await, Ok(Followed::Running));
}

#[tokio::test]
async fn cvm_030_the_servers_of_each_page_have_their_public_address() {
    let page = |status: &str, links: &str| {
        format!(r#"{{"droplets":[{DROPLET}],"links":{links}}}"#).replace("STATUS", status)
    };
    let next =
        r#"{"pages":{"next":"https://api.digitalocean.com/v2/droplets?page=2&per_page=200"}}"#;
    let last =
        r#"{"pages":{"prev":"https://api.digitalocean.com/v2/droplets?page=1&per_page=200"}}"#;
    let fake = get(
        Fake::default(),
        "droplets?per_page=200&page=1",
        (200, &page("active", next)),
    );
    let fake = get(
        fake,
        "droplets?per_page=200&page=2",
        (200, &page("off", last)),
    );
    let servers = account(&fake).servers().await.expect("the servers");
    let states: Vec<ServerState> = servers.iter().map(|server| server.state).collect();
    assert_eq!(states, [ServerState::Running, ServerState::Off]);
    assert_eq!(servers[0].address.as_deref(), Some("203.0.113.9"));
    assert_eq!(servers[0].location, "fra1");
}

#[tokio::test]
async fn cvm_030_a_server_that_is_gone_is_none_and_its_delete_is_done() {
    let gone = (404, r#"{"id":"not_found","message":"gone"}"#);
    let fake = get(Fake::default(), "droplets/42", gone).on(
        Method::Delete,
        &format!("{API}/droplets/42"),
        gone,
    );
    let account = account(&fake);
    assert_eq!(account.server("42").await, Ok(None));
    assert_eq!(account.delete("42").await, Ok(()));
    let refused = account.delete("../volumes/1").await;
    assert_eq!(refused, Err(ProviderError::NotFound));
    assert_eq!(fake.asked().len(), 2);
}

#[tokio::test]
async fn cvm_030_an_account_has_the_name_of_its_team_when_the_token_can_read_it() {
    let droplets = (200, r#"{"droplets":[],"links":{}}"#);
    let named = r#"{"account":{"name":"Sammy","team":{"name":"My Team"}}}"#;
    for (answer, label) in [
        ((200, named), "My Team"),
        ((403, r#"{"message":"no"}"#), "DigitalOcean"),
    ] {
        let fake = get(Fake::default(), "droplets?per_page=1", droplets);
        let fake = get(fake, "account", answer);
        let connected = account(&fake).connect().await;
        assert_eq!(connected.map(|one| one.label), Ok(label.to_owned()));
    }
}

#[tokio::test]
async fn cvm_030_a_refusal_has_the_words_of_the_provider() {
    let refusal =
        r#"{"id":"unprocessable_entity","message":"Size is not available in this region."}"#;
    let fake = Fake::default().on(Method::Post, &format!("{API}/droplets"), (422, refusal));
    let answer = account(&fake)
        .create(&order("fra1", "s-1vcpu-1gb", "ubuntu-24-04-x64"), &boot())
        .await;
    let words = "Size is not available in this region.".to_owned();
    assert_eq!(answer, Err(ProviderError::Refused(words)));
}
