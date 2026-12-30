//! A server that outlives its sign-in takes the token stored since then (MCP-001, CMD-012).

use anima_cli::auth::token_file::TokenFile;
use anima_cli::hub::{Origin, Token};
use serde_json::{Value, json};
use zeroize::Zeroizing;

use super::session::{API_KEY, Desk, LOGIN_TOKEN, after_sign_in, assert_protocol_only, hub};
use crate::fleet::devices::{detail, fixture_devices, page};
use crate::kit::fake_hub::{FakeHub, data, refusal};

const NEWER_TOKEN: &str = "newer-login-token-for-mcp-tests";
/// An empty `ANIMA_TOKEN` counts as none, so the server reads the store.
const FROM_STORE: &str = "";
const SEARCH: &str = "anima_devices_search";

fn store(desk: &Desk, hub: &FakeHub, token: &str) {
    let origin = Origin::parse(&hub.origin).expect("an origin");
    let token = Token::new(Zeroizing::new(token.to_owned())).expect("a token");
    TokenFile::new(&desk.anima().config_dir())
        .write(&origin, &token)
        .expect("stored");
}

/// The token of each request of a tool that reached the hub, in order.
fn asked_with(hub: &FakeHub) -> Vec<String> {
    after_sign_in(hub)
        .into_iter()
        .map(|seen| {
            seen.authorization
                .unwrap_or_default()
                .replace("Bearer ", "")
        })
        .collect()
}

fn signed_out() -> Value {
    refusal("UNAUTHENTICATED", "Sign in to continue.")
}

#[tokio::test]
async fn mcp_001_a_refused_token_gives_way_to_the_one_stored_since_the_start() {
    let hub = hub().await;
    let devices = fixture_devices();
    let id = &devices[0]["id"];
    hub.answer("DeviceGet", signed_out())
        .answer("DeviceGet", detail(&devices[0]))
        .answer(
            "WebList",
            data(json!({ "device": { "id": id, "name": devices[0]["name"],
                "webInterfaces": [], "webInterfaceSuggestions": [] } })),
        )
        .answer("DeviceList", page(&devices[..1], None, 1));
    let desk = Desk::new();
    store(&desk, &hub, LOGIN_TOKEN);
    let mut session = desk.open(&hub, FROM_STORE, &[]).await;
    store(&desk, &hub, NEWER_TOKEN);

    let found = session
        .tool("anima_device_get", json!({ "device": id }))
        .await;
    assert_eq!(&found["device"]["id"], id);
    session.tool(SEARCH, json!({ "name": "a" })).await;

    let operations: Vec<String> = after_sign_in(&hub)
        .into_iter()
        .map(|seen| seen.operation)
        .collect();
    assert_eq!(
        operations,
        ["DeviceGet", "DeviceGet", "WebList", "DeviceList"]
    );
    assert_eq!(
        asked_with(&hub),
        [LOGIN_TOKEN, NEWER_TOKEN, NEWER_TOKEN, NEWER_TOKEN]
    );
    let (printed, stderr) = session.finish().await;
    for token in [LOGIN_TOKEN, NEWER_TOKEN] {
        assert_protocol_only(&printed, &stderr, token);
    }
}

#[tokio::test]
async fn mcp_001_a_refusal_stands_when_no_newer_sign_in_may_take_over() {
    // The token at the start, whether it is stored, the token stored later, the requests.
    let cases: [(&str, bool, &str, &[&str]); 5] = [
        (LOGIN_TOKEN, true, LOGIN_TOKEN, &[LOGIN_TOKEN]),
        (LOGIN_TOKEN, true, API_KEY, &[LOGIN_TOKEN]),
        (API_KEY, true, NEWER_TOKEN, &[API_KEY]),
        (LOGIN_TOKEN, false, NEWER_TOKEN, &[LOGIN_TOKEN]),
        // The hub refuses the newer one too: one repeat, not more.
        (LOGIN_TOKEN, true, NEWER_TOKEN, &[LOGIN_TOKEN, NEWER_TOKEN]),
    ];
    for (first, stored, later, requests) in cases {
        let hub = hub().await;
        hub.answer("DeviceList", signed_out());
        let desk = Desk::new();
        if stored {
            store(&desk, &hub, first);
        }
        let variable = if stored { FROM_STORE } else { first };
        let mut session = desk.open(&hub, variable, &[]).await;
        store(&desk, &hub, later);

        let answer = session.refused(SEARCH, json!({ "name": "a" })).await;
        let text = answer["content"][0]["text"].as_str().expect("a sentence");
        assert!(text.contains("anima auth login"), "{text}");
        assert_eq!(asked_with(&hub), requests, "{first} then {later}");
        session.finish().await;
    }
}
