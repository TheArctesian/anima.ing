//! MET-026 to MET-031 through the hub's routes; a batch without `drives` (an older daemon) leaves them.

use axum::http::StatusCode;
use chrono::{DateTime, TimeDelta, Utc};
use serde_json::{Value, json};
use sqlx::PgPool;

use crate::daemon::{
    batches::{batch, point},
    harness::{Daemons, PVE_01, pushing_now},
};

const STORAGE: &str = "query($id: ID!) { device(id: $id) {
    readings { diskPercent diskMount otherDrives }
    storage { drives { name kind sizeBytes mounted readBps writeBps busyPercent
        mounts { path usedBytes sizeBytes percent } } } } }";

fn pop_os_drives() -> Value {
    json!([
        { "name": "nvme0n1", "kind": "nvme", "sizeBytes": 1_000_204_886_016_u64, "mounts": [] },
        { "name": "nvme1n1", "kind": "nvme", "sizeBytes": 1_000_204_886_016_u64, "mounts": ["/", "/boot/efi"] },
        { "name": "sda", "kind": "hdd", "sizeBytes": 24_000_277_250_048_u64, "mounts": [] },
        { "name": "sdb", "kind": "hdd", "sizeBytes": 8_001_563_222_016_u64, "mounts": [] }
    ])
}

fn storage_batch(at: DateTime<Utc>, drives: Option<Value>) -> Value {
    let series = json!([
        { "kind": "disk_percent", "label": "/" },
        { "kind": "disk_bytes", "label": "/" },
        { "kind": "disk_percent", "label": "/boot/efi" },
        { "kind": "disk_read_bps", "label": "nvme1n1" },
        { "kind": "disk_write_bps", "label": "nvme1n1" },
        { "kind": "disk_busy_percent", "label": "nvme1n1" }
    ]);
    let means = json!([
        81.0,
        810_000_000_000.0_f64,
        6.0,
        1_048_576.0,
        524_288.0,
        12.5
    ]);
    let mut pushed = batch(PVE_01, series, vec![point(at, means)]);
    if let Some(drives) = drives {
        pushed["drives"] = drives;
    }
    pushed
}

async fn drive_names(pool: &PgPool) -> Vec<String> {
    sqlx::query_scalar("SELECT name FROM metrics.drives WHERE device_id = $1::uuid ORDER BY name")
        .bind(PVE_01)
        .fetch_all(pool)
        .await
        .unwrap()
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../fixtures", scripts("devices"))
)]
async fn met_027_pushed_drives_replace_the_stored_ones_and_a_batch_without_them_keeps_them(
    pool: PgPool,
) {
    let now = pushing_now(&pool).await;
    let daemons = Daemons::at(&pool, now).await;
    let token = daemons.token_for(PVE_01).await;
    let at = |step: i64| now - TimeDelta::seconds(40 - 10 * step);

    let older_daemon = storage_batch(at(0), None);
    assert_eq!(
        daemons.push(&token, &older_daemon).await.0,
        StatusCode::NO_CONTENT
    );
    assert_eq!(drive_names(&pool).await, Vec::<String>::new());

    let first = storage_batch(at(1), Some(pop_os_drives()));
    assert_eq!(daemons.push(&token, &first).await.0, StatusCode::NO_CONTENT);
    assert_eq!(
        drive_names(&pool).await,
        ["nvme0n1", "nvme1n1", "sda", "sdb"]
    );

    let unchanged = storage_batch(at(2), None);
    assert_eq!(
        daemons.push(&token, &unchanged).await.0,
        StatusCode::NO_CONTENT
    );
    assert_eq!(drive_names(&pool).await.len(), 4, "absent means unchanged");

    let fewer = json!([{ "name": "nvme1n1", "kind": "nvme", "sizeBytes": 1, "mounts": ["/"] }]);
    let replaced = storage_batch(at(3), Some(fewer));
    assert_eq!(
        daemons.push(&token, &replaced).await.0,
        StatusCode::NO_CONTENT
    );
    assert_eq!(drive_names(&pool).await, ["nvme1n1"]);
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../fixtures", scripts("devices"))
)]
async fn met_027_a_drive_list_that_breaks_k8_is_malformed_and_stores_nothing(pool: PgPool) {
    let now = pushing_now(&pool).await;
    let daemons = Daemons::at(&pool, now).await;
    let token = daemons.token_for(PVE_01).await;
    let hostile = json!([{ "name": "sda", "kind": "hdd", "sizeBytes": 1, "mounts": ["relative"] }]);
    let (status, _) = daemons
        .push(
            &token,
            &storage_batch(now - TimeDelta::seconds(10), Some(hostile)),
        )
        .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(drive_names(&pool).await, Vec::<String>::new());
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../fixtures", scripts("devices"))
)]
async fn met_029_storage_lists_each_drive_with_its_mounts_and_activity_and_the_card_its_mount(
    pool: PgPool,
) {
    let now = pushing_now(&pool).await;
    let daemons = Daemons::at(&pool, now).await;
    let token = daemons.token_for(PVE_01).await;
    let pushed = storage_batch(now - TimeDelta::seconds(10), Some(pop_os_drives()));
    assert_eq!(
        daemons.push(&token, &pushed).await.0,
        StatusCode::NO_CONTENT
    );

    let answer = daemons.operate(STORAGE, json!({ "id": PVE_01 })).await;
    let device = &answer["data"]["device"];
    assert_eq!(
        device["readings"],
        json!({ "diskPercent": 81.0, "diskMount": "/", "otherDrives": 3 }),
        "{answer}"
    );
    let drives = device["storage"]["drives"].as_array().unwrap();
    let rows: Vec<(&Value, &Value, &Value)> = drives
        .iter()
        .map(|row| (&row["name"], &row["kind"], &row["mounted"]))
        .collect();
    assert_eq!(
        rows,
        [
            (&json!("nvme1n1"), &json!("NVME"), &json!(true)),
            (&json!("nvme0n1"), &json!("NVME"), &json!(false)),
            (&json!("sda"), &json!("HDD"), &json!(false)),
            (&json!("sdb"), &json!("HDD"), &json!(false)),
        ]
    );
    let system = &drives[0];
    assert_eq!(system["readBps"], json!(1_048_576.0));
    assert_eq!(system["busyPercent"], json!(12.5));
    assert_eq!(
        system["mounts"][0],
        json!({ "path": "/", "usedBytes": 810_000_000_000.0_f64, "sizeBytes": 1_000_000_000_000.0_f64, "percent": 81.0 })
    );
    assert_eq!(
        system["mounts"][1],
        json!({ "path": "/boot/efi", "usedBytes": null, "sizeBytes": null, "percent": 6.0 })
    );
    assert_eq!(drives[2]["sizeBytes"], json!(24_000_277_250_048.0_f64));
    assert_eq!(drives[2]["mounts"], json!([]));
    assert_eq!(drives[2]["readBps"], Value::Null, "no activity yet");
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../fixtures", scripts("devices"))
)]
async fn workspace_storage_from_accepted_push_only(pool: PgPool) {
    let now = pushing_now(&pool).await;
    let daemons = Daemons::served(&pool, now).await;
    let token = daemons.token_for(PVE_01).await;
    let query = "query($id:ID!){ device(id:$id){ storage{ report{ dockerMount folders{path mount bytes} } } } }";
    let mut pushed = storage_batch(now - TimeDelta::seconds(20), Some(pop_os_drives()));
    pushed["storage"] = json!({"sampledAt":now,"dockerMount":"/","folders":[{"path":"/cache","mount":"/","bytes":4096}]});
    assert_eq!(
        daemons.push(&token, &pushed).await.0,
        StatusCode::NO_CONTENT
    );
    let read = daemons.operate(query, json!({"id":PVE_01})).await;
    assert_eq!(
        read["data"]["device"]["storage"]["report"]["folders"][0]["bytes"], 4096.0,
        "{read}"
    );
    let mut older = storage_batch(now - TimeDelta::seconds(10), None);
    older["storage"] =
        json!({"sampledAt":now-TimeDelta::minutes(5),"dockerMount":null,"folders":[]});
    assert_eq!(daemons.push(&token, &older).await.0, StatusCode::NO_CONTENT);
    assert_eq!(daemons.operate(query, json!({"id":PVE_01})).await, read);
    daemons.clock.advance(TimeDelta::minutes(30));
    let stale = daemons.operate(query, json!({"id":PVE_01})).await;
    assert!(stale["data"]["device"]["storage"]["report"].is_null());
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../fixtures", scripts("devices"))
)]
async fn workspace_storage_folders_follow_this_device(pool: PgPool) {
    use axum::{body::Body, http::Request};
    let now = pushing_now(&pool).await;
    let d = Daemons::served(&pool, now).await;
    let token = d.token_for(PVE_01).await;
    let edit = "mutation($id:ID!,$ids:[String!]){setStorageFolders(deviceId:$id,folderIds:$ids)}";
    let read = "query($id:ID!){device(id:$id){storage{folderIds}}}";
    let bad = d.operate(edit, json!({"id":PVE_01,"ids":["/etc"]})).await;
    assert!(bad["errors"].is_array());
    let id = daemon_core::wire::folder_id("/var/log");
    for (seconds, selection) in [(40, json!([id])), (30, json!([])), (20, Value::Null)] {
        let saved = d.operate(edit, json!({"id":PVE_01,"ids":selection})).await;
        assert_eq!(saved["data"]["setStorageFolders"], true, "{saved}");
        let result = d.operate(read, json!({"id":PVE_01})).await;
        assert_eq!(
            result["data"]["device"]["storage"]["folderIds"], selection,
            "{result}"
        );
        let batch = storage_batch(now - TimeDelta::seconds(seconds), None);
        let request = Request::post("/daemon/v1/push")
            .header("content-type", "application/json")
            .header("authorization", format!("Bearer {token}"))
            .header("x-anima-storage", "1")
            .body(Body::from(batch.to_string()))
            .unwrap();
        let (status, text) = d.send(request, crate::daemon::harness::PERMITTED).await;
        assert_eq!(status, StatusCode::OK, "{text}");
        let answer: Value = serde_json::from_str(&text).unwrap();
        assert_eq!(answer["storageFolders"], json!({"selected":selection}));
    }
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../fixtures", scripts("devices"))
)]
async fn workspace_browse_returns_one_device_page(pool: PgPool) {
    use axum::{body::Body, http::Request};
    let now = pushing_now(&pool).await;
    let d = Daemons::served(&pool, now).await;
    let token = d.token_for(PVE_01).await;
    let query = "query($id:ID!){device(id:$id){storageDirectory{path more children{id path}}}}";
    let read = d.operate(query, json!({"id":PVE_01}));
    let reply = async {
        let send = async |body: Value| {
            let request = Request::post("/daemon/v1/push")
                .header("content-type", "application/json")
                .header("authorization", format!("Bearer {token}"))
                .header("x-anima-storage", "1")
                .body(Body::from(body.to_string()))
                .unwrap();
            let (status, text) = d.send(request, crate::daemon::harness::PERMITTED).await;
            assert_eq!(status, StatusCode::OK, "{text}");
            serde_json::from_str::<Value>(&text).unwrap()
        };
        tokio::time::sleep(std::time::Duration::from_millis(150)).await;
        let first = send(storage_batch(now - TimeDelta::seconds(20), None)).await;
        let mut ticket = first["browseFolders"]["ticket"].clone();
        for _ in 0..20 {
            if ticket.is_string() {
                break;
            }
            tokio::time::sleep(std::time::Duration::from_millis(50)).await;
            ticket=send(json!({"device":PVE_01,"storageDirectory":"poll"})).await["browseFolders"]["ticket"].clone();
        }
        assert!(ticket.is_string(), "{first}");
        let page = json!({"parent":"/","children":["/builds"],"more":false});
        send(json!({"device":PVE_01,"storageDirectory":{"reply":{"ticket":ticket,"page":page}}}))
            .await;
    };
    let (result, ()) = tokio::join!(read, reply);
    let child = &result["data"]["device"]["storageDirectory"]["children"][0];
    assert_eq!(child["path"], "/builds", "{result}");
    assert_eq!(child["id"], daemon_core::wire::folder_id("/builds"));
    let edit = "mutation($id:ID!,$ids:[String!]){setStorageFolders(deviceId:$id,folderIds:$ids)}";
    for ids in [json!([child["id"]]), json!([])] {
        let result = d.operate(edit, json!({"id":PVE_01,"ids":ids})).await;
        assert_eq!(result["data"]["setStorageFolders"], true, "{result}");
    }
    let saved = d
        .operate(
            "query($id:ID!){device(id:$id){storage{folderIds savedFolderIds folderPaths}}}",
            json!({"id":PVE_01}),
        )
        .await;
    assert_eq!(
        saved["data"]["device"]["storage"],
        json!({"folderIds":[],"savedFolderIds":[child["id"]],"folderPaths":["/builds"]}),
        "{saved}"
    );
}
