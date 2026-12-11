//! The place "the hub" on a one-click hub (R-782, TH220): the node of the same computer serves
//! it. A session or a bot placed on the hub becomes a start or a bot on that node; with no
//! enrolled daemon of that computer the hub reports `NOT_INSTALLED` with "This hub has no runner
//! on this computer."

use std::{collections::BTreeMap, path::Path};

use anima_hub::config::{Config, from_env};
use serde_json::{Value, json};
use sqlx::PgPool;

use super::{
    PROJECT,
    session_starts::{code, ready},
};
use crate::daemon::harness::{DOCKER_HOST, Daemons, PVE_01, pushing_now};

const START: &str = "mutation($input: AgentSessionStartInput!) {
    startAgentSession(input: $input) { launch state }
}";
const RUNNER: &str = "{ hubRunner { state slots programs { program } } }";
const MAKE_BOT: &str =
    "mutation($input: BotInput!) { makeBot(input: $input) { place { deviceId folder } } }";
const NO_NODE: &str = "NOT_INSTALLED: This hub has no runner on this computer.";

/// A one-click hub (link mode) whose computer keeps the daemon folder `daemon`.
fn one_click(daemon: &Path) -> Config {
    let env: BTreeMap<String, String> = [
        ("ANIMA_LINK_SOCKET", "/run/anima/link.sock".to_owned()),
        (
            "ANIMA_THIS_COMPUTER_DAEMON",
            daemon.to_string_lossy().into_owned(),
        ),
    ]
    .into_iter()
    .map(|(name, value)| (name.to_owned(), value))
    .collect();
    from_env(&env).unwrap()
}

/// The folder of a daemon enrolled as `device`, as `anima-daemon enrol` leaves it.
fn daemon_folder(device: &str) -> tempfile::TempDir {
    let folder = tempfile::tempdir().unwrap();
    let config = json!({"hub": "unix:/tmp/link.sock", "device": device, "deviceName": "here"});
    std::fs::write(folder.path().join("daemon.json"), config.to_string()).unwrap();
    folder
}

fn session(launch: &str) -> Value {
    json!({"input": {
        "launch": launch, "program": "codex", "project": "github.com/acme/app",
        "prompt": "Synthetic session prompt",
    }})
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../fixtures", scripts("devices"))
)]
async fn r782_a_session_on_the_hub_of_a_one_click_hub_starts_on_its_computer(pool: PgPool) {
    let (_daemons, _token) = ready(&pool, "on").await;
    let folder = daemon_folder(PVE_01);
    let hub = Daemons::configured(&pool, pushing_now(&pool).await, one_click(folder.path())).await;

    let launch = "00000000-0000-4000-8000-000000000b01";
    let started = hub.operate(START, session(launch)).await;
    assert_eq!(
        started["data"]["startAgentSession"]["state"], "queued",
        "{started}"
    );
    let (device, placement): (Option<uuid::Uuid>, String) = sqlx::query_as(
        "SELECT device_id, placement FROM agent_threads.launches WHERE launch_id = $1::uuid",
    )
    .bind(launch)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(
        device.map(|id| id.to_string()).as_deref(),
        Some(PVE_01),
        "the node of this computer"
    );
    assert_eq!(
        placement, "node",
        "recorded and shown as a start on that node"
    );

    let runner = hub.operate(RUNNER, json!({})).await;
    assert_eq!(runner["data"]["hubRunner"]["state"], "READY", "{runner}");
    assert_eq!(
        runner["data"]["hubRunner"]["slots"], 0,
        "no runner of its own"
    );
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../fixtures", scripts("devices"))
)]
async fn r782_a_one_click_hub_with_no_daemon_of_its_computer_reports_not_installed(pool: PgPool) {
    let (_daemons, _token) = ready(&pool, "on").await;
    let empty = tempfile::tempdir().unwrap();
    // `docker-host` is a device of the hub whose daemon was never enrolled.
    let other = daemon_folder(DOCKER_HOST);
    let stranger = daemon_folder("0190a000-0000-7000-8002-0000000000ff");
    for folder in [empty.path(), other.path(), stranger.path()] {
        let hub = Daemons::configured(&pool, pushing_now(&pool).await, one_click(folder)).await;
        let refused = hub
            .operate(START, session("00000000-0000-4000-8000-000000000b02"))
            .await;
        assert_eq!(code(&refused), "UNAVAILABLE", "{refused}");
        assert_eq!(refused["errors"][0]["message"], NO_NODE, "{refused}");
        let runner = hub.operate(RUNNER, json!({})).await;
        assert_eq!(
            runner["data"]["hubRunner"]["state"], "NOT_INSTALLED",
            "{runner}"
        );
    }
    let launches: i64 = sqlx::query_scalar("SELECT count(*) FROM agent_threads.launches")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(launches, 0, "no start reached the hub or a node");
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../fixtures", scripts("devices"))
)]
async fn r782_a_bot_placed_on_a_one_click_hub_is_a_bot_on_its_computer(pool: PgPool) {
    let (_daemons, _token) = ready(&pool, "on").await;
    let repository: uuid::Uuid =
        sqlx::query_scalar("SELECT id FROM projects.repositories WHERE project_id = $1::uuid")
            .bind(PROJECT)
            .fetch_one(&pool)
            .await
            .unwrap();
    let bot = json!({"input": {
        "name": "nightly", "program": "codex", "projectId": PROJECT,
        "repositoryId": repository.to_string(), "instructions": "Synthetic instructions",
        "events": ["MENTION"], "workers": 0,
    }});
    let folder = daemon_folder(PVE_01);
    let hub = Daemons::configured(&pool, pushing_now(&pool).await, one_click(folder.path())).await;
    let made = hub.operate(MAKE_BOT, bot.clone()).await;
    assert_eq!(
        made["data"]["makeBot"]["place"],
        json!({"deviceId": PVE_01, "folder": "/var/code/example"}),
        "{made}"
    );

    let empty = tempfile::tempdir().unwrap();
    let hub = Daemons::configured(&pool, pushing_now(&pool).await, one_click(empty.path())).await;
    let mut second = bot;
    second["input"]["name"] = json!("second");
    let refused = hub.operate(MAKE_BOT, second).await;
    assert_eq!(code(&refused), "UNAVAILABLE", "{refused}");
    assert_eq!(refused["errors"][0]["message"], NO_NODE, "{refused}");
}
