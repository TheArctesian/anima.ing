//! `linkRelay` through the hub (HMD-083): it says what `relay.show` of the link says, and guesses nothing.

use std::sync::{Arc, Mutex};

use serde_json::{Value, json};
use sqlx::PgPool;

use super::control::{FakeLink, api_key, code, hub_over, ok};

const RELAY: &str =
    "{ linkRelay { relay { name nodes kind } next { name nodes kind } moveStartedAt } }";

/// A link whose `relay.show` answers what the test last put there.
fn telling() -> (FakeLink, Arc<Mutex<Value>>) {
    let told = Arc::new(Mutex::new(Value::Null));
    let answered = told.clone();
    let link = FakeLink::start(move |request| {
        assert_eq!(request, &json!({ "verb": "relay.show" }));
        ok(&answered.lock().unwrap())
    });
    (link, told)
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn hmd_083_link_relay_gives_each_relay_and_the_start_of_a_move_of_the_hub(pool: PgPool) {
    let (link, told) = telling();
    let (hub, token) = hub_over(&pool, &link).await;
    let read = api_key(&hub, &token, "READ").await;
    let shared = json!({ "name": "ams", "nodes": ["derp1.example", "derp2.example:8443"], "kind": "SHARED" });
    let own = json!({ "name": "a.example.net", "nodes": ["a.example.net", "b.example.net"], "kind": "OWN" });

    // A move of the hub, the announcement of an operator, and no move.
    for (reply, relay) in [
        (
            json!({
                "relay": "ams", "nodes": ["derp1.example", "derp2.example:8443"], "kind": "shared",
                "next": "a.example.net", "nextNodes": ["a.example.net", "b.example.net"], "nextKind": "own",
                "since": "2030-05-06T07:08:09.5Z",
                "events": [{ "at": "2030-05-06T07:08:09.5Z", "step": "started", "from": "ams", "to": "a.example.net" }],
            }),
            json!({ "relay": shared, "next": own, "moveStartedAt": "2030-05-06T07:08:09.500+00:00" }),
        ),
        (
            json!({
                "relay": "ams", "nodes": ["derp1.example", "derp2.example:8443"], "kind": "shared",
                "next": "a.example.net", "nextNodes": ["a.example.net", "b.example.net"], "nextKind": "own",
            }),
            json!({ "relay": shared, "next": own, "moveStartedAt": null }),
        ),
        (
            json!({ "relay": "a.example.net", "nodes": ["a.example.net", "b.example.net"], "kind": "own" }),
            json!({ "relay": own, "next": null, "moveStartedAt": null }),
        ),
    ] {
        *told.lock().unwrap() = reply;
        for caller in [&token, &read] {
            let response = hub.post(Some(caller), RELAY, json!({})).await;
            assert_eq!(response["data"]["linkRelay"], relay, "{response}");
        }
    }
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn hmd_083_a_reply_without_the_nodes_or_the_kind_is_unavailable_not_guessed(pool: PgPool) {
    let (link, told) = telling();
    let (hub, token) = hub_over(&pool, &link).await;
    let relay = json!({ "relay": "a.example.net", "nodes": ["a.example.net"], "kind": "own" });
    let mut no_next_kind = relay.clone();
    no_next_kind["next"] = json!("b.example.net");
    no_next_kind["nextNodes"] = json!(["b.example.net"]);

    // The first is the reply of a link that is older than this read.
    for reply in [json!({ "relay": "a.example.net" }), no_next_kind] {
        *told.lock().unwrap() = reply.clone();
        let response = hub.post(Some(&token), RELAY, json!({})).await;
        assert_eq!(code(&response), "UNAVAILABLE", "{reply}: {response}");
    }
}
