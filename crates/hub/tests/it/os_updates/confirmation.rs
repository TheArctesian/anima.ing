use std::sync::{Arc, Mutex};

use anima_hub::{
    clock::{Clock, FixedClock},
    fleet::{events::Bus, targets::AddressPolicy},
};
use serde_json::{Value, json};
use sqlx::PgPool;
use tokio::io::{AsyncReadExt as _, AsyncWriteExt as _};

use crate::{
    hub::{Hub, dependencies, set_operator, start},
    local_socket,
};

/// `pve-01` of the fixture `devices`, given an address of the link (HMD-048).
const DEVICE: &str = "0190a000-0000-7000-8002-000000000001";
const ADDRESS: &str = "fd41:4e49:4d41::7";

const SWITCH: &str = "mutation($device: ID!, $action: OsUpdateAction!, $revision: String) {
    requestDeviceOsUpdate(deviceId: $device, input: {action: $action, reviewRevision: $revision}) }";

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn remote_os_restart_requires_confirmation_and_a_review_before_contacting_a_device(
    pool: PgPool,
) {
    set_operator(&pool).await;
    let hub = Hub::new(&pool, start());
    let token = hub.token().await;
    let query = "mutation($action: OsUpdateAction!, $confirmed: Boolean!, $revision: String) {
        requestDeviceOsUpdate(deviceId: \"00000000-0000-0000-0000-000000000001\",
        input: {action: $action, confirmed: $confirmed, reviewRevision: $revision}) }";
    let review = "a".repeat(64);
    for action in ["ACTIVATE", "ROLLBACK", "SCHEDULE"] {
        for (confirmed, revision, expected) in [
            (
                false,
                Some(review.as_str()),
                "Confirm restarting the device first.",
            ),
            (true, None, "Review the current update before restarting."),
            (
                true,
                Some("wrong-shape"),
                "Review the current update before restarting.",
            ),
        ] {
            let answer = hub
                .post(
                    Some(&token),
                    query,
                    json!({
                        "action": action, "confirmed": confirmed, "revision": revision,
                    }),
                )
                .await;
            assert_eq!(answer["errors"][0]["extensions"]["code"], "VALIDATION");
            assert_eq!(answer["errors"][0]["message"], expected);
        }
        let query = if action == "SCHEDULE" {
            query.replace(
                "reviewRevision: $revision",
                r#"reviewRevision: $revision, startsAt: "1900000000", endsAt: "1900003600""#,
            )
        } else {
            query.to_owned()
        };
        let valid = hub
            .post(
                Some(&token),
                &query,
                json!({
                    "action": action, "confirmed": true, "revision": review,
                }),
            )
            .await;
        assert_eq!(valid["errors"][0]["extensions"]["code"], "NOT_FOUND");
    }
}

/// A hub that reaches [`DEVICE`] through a fake link, with the frames that the update service of
/// the device received.
struct Reached {
    hub: Hub,
    frames: Arc<Mutex<Vec<String>>>,
    _folder: tempfile::TempDir,
}

async fn reached(pool: &PgPool) -> Reached {
    set_operator(pool).await;
    sqlx::query("update devices.devices set host = $1 where id = $2::uuid")
        .bind(ADDRESS)
        .bind(DEVICE)
        .execute(pool)
        .await
        .unwrap();
    let folder = tempfile::tempdir().unwrap();
    local_socket::protect(folder.path());
    let path = folder.path().join("dial.sock");
    let listener = local_socket::Listener::bind(&path).unwrap();
    let frames = Arc::new(Mutex::new(Vec::new()));
    tokio::spawn(update_service(listener, Arc::clone(&frames)));
    let clock: Arc<dyn Clock> = Arc::new(FixedClock(start()));
    let mut parts = dependencies(pool, clock, Bus::new(16));
    parts.policy = AddressPolicy::default().reaching_link(Some(path));
    Reached {
        hub: Hub::serving(pool, parts),
        frames,
        _folder: folder,
    }
}

/// The link and the update service of the device: each connection gets the greeting, gives one
/// frame, which is kept, and gets the answer "requested".
async fn update_service(listener: local_socket::Listener, frames: Arc<Mutex<Vec<String>>>) {
    let dial = format!("os-update {ADDRESS}\n");
    while let Ok(mut stream) = local_socket::accept(&listener).await {
        let mut line = vec![0; dial.len()];
        stream.read_exact(&mut line).await.unwrap();
        assert_eq!(line, dial.as_bytes());
        stream
            .write_all(b"ok\nANIMA-UPDATE/1 status check download activate rollback\n")
            .await
            .unwrap();
        let mut frame = Vec::new();
        while frame.last() != Some(&b'\n') {
            frame.push(stream.read_u8().await.unwrap());
        }
        frames
            .lock()
            .unwrap()
            .push(String::from_utf8(frame).unwrap());
        stream
            .write_all(br#"{"ok":true,"value":{"requested":true}}"#)
            .await
            .unwrap();
        stream.shutdown().await.unwrap();
    }
}

/// The changes of the audit entries of [`DEVICE`], oldest first.
async fn device_audits(pool: &PgPool) -> Vec<Value> {
    sqlx::query_scalar(
        "select change from events.audit_log where target_type = 'device' and target_id = $1
         order by at, id",
    )
    .bind(DEVICE)
    .fetch_all(pool)
    .await
    .unwrap()
}

/// R-905: the automatic switch needs no restart confirmation and refuses a restart review; each
/// request that a login token makes sends its one frame and writes one audit entry.
#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../fixtures", scripts("devices"))
)]
async fn r_905_the_automatic_switch_takes_no_review_and_each_request_is_audited(pool: PgPool) {
    let reached = reached(&pool).await;
    let token = reached.hub.token().await;
    for action in ["AUTOMATIC_ON", "AUTOMATIC_OFF"] {
        let reviewed = reached
            .hub
            .post(
                Some(&token),
                SWITCH,
                json!({ "device": DEVICE, "action": action, "revision": "a".repeat(64) }),
            )
            .await;
        assert_eq!(
            reviewed["errors"][0]["extensions"]["code"], "VALIDATION",
            "{action}"
        );
        let plain = reached
            .hub
            .post(
                Some(&token),
                SWITCH,
                json!({ "device": DEVICE, "action": action }),
            )
            .await;
        assert_eq!(
            plain,
            json!({ "data": { "requestDeviceOsUpdate": true } }),
            "{action}"
        );
    }
    assert_eq!(
        *reached.frames.lock().unwrap(),
        ["unattended on\n", "unattended off\n"]
    );
    let audits = device_audits(&pool).await;
    let actions: Vec<&Value> = audits.iter().map(|change| &change["osUpdate"]).collect();
    assert_eq!(
        actions,
        [&json!("AutomaticOn"), &json!("AutomaticOff")],
        "one entry for each accepted request, none for a refused one"
    );
}

/// R-905, D-23: an API key, even one that may write, cannot turn the automatic switch; nothing
/// reaches the device and no audit entry is written.
#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../fixtures", scripts("devices"))
)]
async fn r_905_a_write_api_key_cannot_turn_the_automatic_switch(pool: PgPool) {
    let reached = reached(&pool).await;
    let token = reached.hub.token().await;
    let create = "mutation($input: ApiKeyInput!) { createApiKey(input: $input) { secret } }";
    let input = json!({ "name": "writer", "scope": "WRITE", "madeFor": "USER",
        "expiresAt": start() + chrono::TimeDelta::days(30) });
    let created = reached
        .hub
        .post(Some(&token), create, json!({ "input": input }))
        .await;
    let key = created["data"]["createApiKey"]["secret"]
        .as_str()
        .unwrap_or_else(|| panic!("{created}"));
    for action in ["AUTOMATIC_ON", "AUTOMATIC_OFF"] {
        let refused = reached
            .hub
            .post(
                Some(key),
                SWITCH,
                json!({ "device": DEVICE, "action": action }),
            )
            .await;
        assert_eq!(
            refused["errors"][0]["extensions"]["code"], "FORBIDDEN",
            "{action}: {refused}"
        );
        assert_eq!(refused["data"], Value::Null, "{action}");
    }
    assert!(reached.frames.lock().unwrap().is_empty());
    assert_eq!(device_audits(&pool).await, Vec::<Value>::new());
}
