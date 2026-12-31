//! The K1 read `hubRunner` (K12 Section 12, task TH215): who may read it, and what it shows of a
//! hub with no runner, a runner with no channel, and a runner that proved itself on the socket.

use std::{sync::Arc, time::Duration};

use anima_hub::{
    clock::{Clock, FixedClock},
    fleet::{
        bots::runner::channel::{
            Link, Timing,
            listen::{self, Listening, Refusals},
        },
        events::Bus,
    },
};
use anima_runner_channel::{
    admission::Need,
    frame,
    handshake::{self, Refusal},
    message::Version,
    proof::Token,
};
use async_trait::async_trait;
use base64::{Engine as _, engine::general_purpose::STANDARD};
use serde_json::{Value, json};
use sqlx::PgPool;
use tokio::net::UnixStream;

use super::Bots;
use crate::hub::{Hub, dependencies, start};

const READ: &str = "{ hubRunner { state version slots activeRuns \
    programs { program version installed } memoryMib processors seenAt egress } }";

pub(super) fn token() -> Token {
    Token::from_file_text(STANDARD.encode([7_u8; 32]).as_bytes()).expect("a token")
}

pub(super) fn version() -> Version {
    Version::new("0.9.3").expect("a version")
}

/// A hub whose runner is `link`.
pub(super) async fn bots_with(pool: &PgPool, link: Link) -> Bots {
    let clock: Arc<dyn Clock> = Arc::new(FixedClock(start()));
    let mut parts = dependencies(pool, clock, Bus::new(16));
    parts.runner = link;
    Bots::serving(pool, Hub::serving(pool, parts)).await
}

pub(super) struct Silent;

#[async_trait]
impl Refusals for Silent {
    async fn refused(&self, _: &Refusal, _: Option<&Version>) {}
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn th215_a_hub_with_no_runner_shows_not_installed_to_any_token(pool: PgPool) {
    let bots = bots_with(&pool, Link::absent()).await;
    let expected = json!({
        "state": "NOT_INSTALLED", "version": null, "slots": 0, "activeRuns": 0, "programs": [],
        "memoryMib": null, "processors": null, "seenAt": null, "egress": "UNKNOWN",
    });
    let person = bots.hub.post(Some(&bots.token), READ, json!({})).await;
    assert_eq!(person["data"]["hubRunner"], expected, "{person}");
    let key = bots.key("READ").await;
    let read = bots.hub.post(Some(&key), READ, json!({})).await;
    assert_eq!(read["data"]["hubRunner"], expected, "{read}");
    let agent = bots.as_agent(READ, json!({})).await;
    assert_eq!(agent["data"]["hubRunner"], expected, "{agent}");
    let anonymous = bots.hub.post(None, READ, json!({})).await;
    assert_eq!(anonymous["data"], Value::Null, "{anonymous}");
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn th215_a_runner_with_no_channel_shows_down(pool: PgPool) {
    let bots = bots_with(&pool, Link::new(Need::PLACEHOLDER)).await;
    let read = bots.hub.post(Some(&bots.token), READ, json!({})).await;
    assert_eq!(read["data"]["hubRunner"]["state"], "DOWN", "{read}");
    assert_eq!(read["data"]["hubRunner"]["egress"], "UNKNOWN", "{read}");
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn th215_a_runner_that_proves_itself_on_the_socket_shows_ready(pool: PgPool) {
    let link = Link::new(Need::PLACEHOLDER);
    let bots = bots_with(&pool, link.clone()).await;
    let folder = tempfile::tempdir().expect("a folder");
    let path = folder.path().join("runner.sock");
    let listening = Listening {
        link,
        token: token(),
        runner_uid: rustix::process::getuid().as_raw(),
        hub_version: version(),
        timing: Timing::K12,
        clock: Arc::new(FixedClock(start())),
        refusals: Arc::new(Silent),
    };
    tokio::spawn(listen::serve(
        listen::bind(&path).expect("bound"),
        Arc::new(listening),
    ));
    let mut stream = UnixStream::connect(&path).await.expect("connected");
    let hub = handshake::prove(&mut stream, &token(), &version())
        .await
        .expect("the hub proves itself");
    assert_eq!(hub.as_str(), "0.9.3");
    let ready = json!({
        "type": "ready", "protocol": 2, "runnerVersion": "0.9.3",
        "catalogue": [{"program": "claude_code", "version": "2.3.1"}, {"program": "codex", "version": "0.71.0"}],
        "installed": [{"program": "codex", "version": "0.71.0"}],
        "slots": 2,
        "limits": {"memoryMib": 4096, "processors": 2.0, "hostMemoryMib": 7820,
            "hostProcessors": 4, "freeDiskMib": 18000},
        "egress": "restricted", "runs": [],
    });
    frame::write(&mut stream, &serde_json::to_vec(&ready).expect("json"))
        .await
        .expect("sent");
    let mut shown = Value::Null;
    for _ in 0..100 {
        let read = bots.hub.post(Some(&bots.token), READ, json!({})).await;
        shown = read["data"]["hubRunner"].clone();
        if shown["state"] == "READY" {
            break;
        }
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    assert_eq!(
        shown,
        json!({
            "state": "READY", "version": "0.9.3", "slots": 2, "activeRuns": 0,
            "programs": [
                {"program": "claude_code", "version": "2.3.1", "installed": false},
                {"program": "codex", "version": "0.71.0", "installed": true},
            ],
            "memoryMib": 4096, "processors": 2.0, "seenAt": "2030-05-05T12:00:00+00:00",
            "egress": "RESTRICTED",
        })
    );
}
