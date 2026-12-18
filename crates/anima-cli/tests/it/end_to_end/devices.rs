//! `anima site` and `anima device` against the real hub (CMD-020, CMD-024, DEV-014).

use serde_json::{Value, json};
use sqlx::PgPool;

use super::words;
use crate::kit::real_hub::RealHub;
use crate::kit::terminal::Terminal;

async fn devices_on(hub: &RealHub, reader: &str) -> Vec<[String; 3]> {
    let query = "{ devices(first: 200) { edges { node { name host site { name } } } } }";
    let data = hub.data(reader, query, json!({})).await;
    let text = |value: &Value| value.as_str().expect("text").to_owned();
    let edges = data["devices"]["edges"].as_array().expect("edges").iter();
    edges
        .map(|edge| {
            let node = &edge["node"];
            let site = &node["site"]["name"];
            [text(&node["name"]), text(&node["host"]), text(site)]
        })
        .collect()
}

fn device(name: &str, host: &str, site: &str) -> [String; 3] {
    [name, host, site].map(str::to_owned)
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn cmd_020_sites_and_devices_round_trip_through_the_hub(pool: PgPool) {
    let hub = RealHub::start(pool).await;
    let reader = hub.login_token().await;
    let anima = hub.anima().with("ANIMA_TOKEN", &reader);

    let site = anima
        .run(&words("site create home --subnet 10.10.0.0/24 --json"))
        .await;
    assert_eq!(site.code, 0, "{site:?}");
    assert_eq!(site.json()["name"], "home", "{site:?}");
    let created = anima
        .run(&words(
            "device create nas --site home --host 10.10.0.5 --json",
        ))
        .await;
    assert_eq!(created.code, 0, "{created:?}");
    let id = created.json()["id"].as_str().expect("an id").to_owned();
    let on_hub = devices_on(&hub, &reader).await;
    assert_eq!(on_hub, [device("nas", "10.10.0.5", "home")]);

    let listed = anima.run(&words("device list --json")).await;
    assert_eq!(listed.code, 0, "{listed:?}");
    let listed = listed.json();
    assert_eq!(listed["totalCount"], 1, "{listed}");
    let node = &listed["edges"][0]["node"];
    let shown = (node["id"].as_str(), node["name"].as_str());
    assert_eq!(shown, (Some(id.as_str()), Some("nas")), "{listed}");
    let got = anima.run(&words("device get nas --json")).await;
    assert_eq!(got.code, 0, "{got:?}");
    assert_eq!(got.json()["id"], id.as_str(), "{got:?}");

    let updated = anima
        .run(&words("device update nas --name vault --host 10.10.0.6"))
        .await;
    assert_eq!(updated.code, 0, "{updated:?}");
    let on_hub = devices_on(&hub, &reader).await;
    assert_eq!(on_hub, [device("vault", "10.10.0.6", "home")]);

    let mut terminal = Terminal::start(&anima, &words("device delete vault --json"));
    terminal.expect("[y/N]").await;
    terminal.type_line("n").await;
    let (code, screen) = terminal.finish().await;
    assert_eq!(code, 1, "{screen}");
    assert!(screen.contains(r#""code":"DECLINED""#), "{screen}");
    let left = devices_on(&hub, &reader).await.len();
    assert_eq!(left, 1, "a declined delete sent nothing");
    let declined = anima.run(&words("device delete vault --json")).await;
    assert_eq!(declined.code, 2, "no terminal and no --yes: {declined:?}");
    assert_eq!(devices_on(&hub, &reader).await.len(), 1);

    let deleted = anima.run(&words("device delete vault --yes --json")).await;
    assert_eq!(deleted.code, 0, "{deleted:?}");
    assert_eq!(deleted.json(), json!(id));
    assert_eq!(devices_on(&hub, &reader).await.len(), 0);
    let gone = anima.run(&words("device get vault")).await;
    assert_eq!(gone.code, 3, "{gone:?}");
}

#[tokio::test]
async fn map_sharing_is_explicit_and_pin_removal_uses_one_request() {
    use crate::kit::{
        Anima,
        fake_hub::{FakeHub, data},
    };
    use crate::mcp::session::LOGIN_TOKEN;
    let hub = FakeHub::start().await;
    let cli = Anima::new()
        .with("ANIMA_HUB", &hub.origin)
        .with("ANIMA_TOKEN", LOGIN_TOKEN);
    hub.answer(
        "SetDevicePlacement",
        data(json!({"setDevicePlacement":true})),
    )
    .answer("ClearDevicePins", data(json!({"clearDevicePins":true})));
    for line in [
        "device placement a --share-location false",
        "device clear-pins a b",
    ] {
        let result = cli.run(&words(line)).await;
        assert_eq!(result.code, 0, "{result:?}");
    }
    let requests = hub.seen();
    assert_eq!(requests.len(), 2);
    assert_eq!(requests[0].variables["input"]["shareLocation"], false);
    assert!(requests[0].variables["input"]["automaticLocation"].is_null());
    assert_eq!(requests[1].variables, json!({"deviceIds":["a","b"]}));
}
