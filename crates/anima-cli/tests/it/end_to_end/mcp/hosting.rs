//! H127 exercises fresh CLI and stdio MCP clients against the same loopback Hub.
//! Two disposable workers sign synthetic reports and never run the approved applications.
mod approval;
mod history;
mod removal;
mod tracking;
mod worker;

use serde_json::{Value, json};
use sqlx::PgPool;
use std::sync::Arc;

use super::{Desk, RealHub, Session, fleet, refused};
use approval::Steps;
use worker::Worker;

const RECOVER: &str = "anima_application_applies";
const WATCH: &str = "anima_hosting_watch";

async fn prepare(hub: &RealHub, token: &str, [first, second]: &[String; 2]) -> [Value; 2] {
    let cli = hub
        .anima()
        .with("ANIMA_TOKEN", token)
        .run(&["hosting", "request", first, "vaultwarden", "--json"])
        .await;
    assert_eq!(cli.code, 0, "{cli:?}");
    let desk = Desk::on(hub.anima());
    desk.save_permissions(&hub.origin, &json!({"read":"allow","change":"allow"}));
    let (mut session, _) = desk.start_at(&hub.origin, token, &[]).await;
    let response = session
        .call(
            "anima_hosting_request",
            json!({"device":second,"entry":"uptime-kuma"}),
        )
        .await;
    session.finish().await;
    let items = [cli.json(), response["structuredContent"]["request"].clone()];
    for (request, device) in items.iter().zip([first, second]) {
        assert_eq!(request["state"], "PENDING_REVIEW", "{response}");
        assert_eq!(request["deviceId"], *device);
        assert!(request["jobId"].is_null());
    }
    items
}

fn text<'a>(value: &'a Value, key: &str) -> &'a str {
    value[key].as_str().unwrap()
}

fn filter(receipt: &Value, device: &str) -> Value {
    json!({"device":device,"recover":true,"application":receipt["applicationId"],
        "state":"done","source":"handoff"})
}

fn args<'a>(receipt: &'a Value, device: &'a str) -> [&'a str; 11] {
    [
        "containers",
        "applies",
        device,
        "--recover",
        "--application",
        text(receipt, "applicationId"),
        "--source",
        "handoff",
        "--state",
        "done",
        "--json",
    ]
}

// Start from only the requester credential, without saved application, machine or job IDs.
async fn rediscover(hub: &RealHub, token: &str, session: &mut Session, expected: &[&Value]) {
    let cli = hub
        .anima()
        .with("ANIMA_TOKEN", token)
        .run(&[
            "containers",
            "applies",
            "--recover",
            "--source",
            "handoff",
            "--json",
        ])
        .await;
    assert_eq!(cli.code, 0, "{cli:?}");
    let mcp = session
        .call(RECOVER, json!({"recover":true,"source":"handoff"}))
        .await;
    assert_eq!(mcp["structuredContent"], cli.json(), "{mcp}");
    let rows = cli.json();
    let rows = rows["rows"].as_array().unwrap();
    assert_eq!(rows.len(), expected.len());
    for (row, receipt) in rows.iter().zip(expected) {
        assert_eq!(row["requestId"], receipt["id"]);
        assert_eq!(row["operationId"], receipt["jobId"]);
    }
}

async fn recover(
    (hub, token): (&RealHub, &str),
    session: &mut Session,
    receipt: &Value,
    device: &str,
) -> Value {
    let cli = hub
        .anima()
        .with("ANIMA_TOKEN", token)
        .run(&args(receipt, device))
        .await;
    assert_eq!(cli.code, 0, "{cli:?}");
    let mcp = session.call(RECOVER, filter(receipt, device)).await;
    assert_eq!(mcp["structuredContent"], cli.json(), "{mcp}");
    cli.json()["rows"].clone()
}

fn check_row(row: &Value, receipt: &Value, health: &str) {
    for (field, key) in [
        ("operationId", "jobId"),
        ("requestId", "id"),
        ("applicationId", "applicationId"),
        ("deviceId", "deviceId"),
    ] {
        assert_eq!(row[field], receipt[key]);
    }
    assert_eq!(row["state"], "DONE");
    assert_eq!(row["source"], "HANDOFF");
    assert_eq!(row["observedHealth"], health.to_uppercase());
}

async fn check(
    (hub, token): (&RealHub, &str),
    session: &mut Session,
    receipt: &Value,
    health: &str,
) {
    let rows = recover((hub, token), session, receipt, text(receipt, "deviceId")).await;
    assert_eq!(rows.as_array().unwrap().len(), 1);
    let row = &rows[0];
    check_row(row, receipt, health);
    let watch = hub
        .anima()
        .with("ANIMA_TOKEN", token)
        .run(&[
            "hosting",
            "watch",
            text(receipt, "id"),
            "--checks",
            "1",
            "--json",
        ])
        .await;
    assert_eq!(watch.code, 0, "{watch:?}");
    let peer = session
        .call(WATCH, json!({"id":receipt["id"],"checks":1}))
        .await;
    assert_eq!(peer["structuredContent"], watch.json());
    assert_eq!(watch.json()["terminal"], true);
    assert_eq!(watch.json()["install"]["operation_id"], row["operationId"]);
    assert_eq!(watch.json()["install"]["observed_health"], health);
    tracking::settled((hub, token), session, receipt, health).await;
}

async fn revoked(hub: &RealHub, token: &str, session: &mut Session, receipt: &Value) {
    let device = text(receipt, "deviceId");
    let watch = [
        "hosting",
        "watch",
        text(receipt, "id"),
        "--checks",
        "1",
        "--json",
    ];
    for (command, tool, input) in [
        (&args(receipt, device)[..], RECOVER, filter(receipt, device)),
        (&watch[..], WATCH, json!({"id":receipt["id"],"checks":1})),
        (
            &tracking::args(text(receipt, "jobId"))[..],
            tracking::TOOL,
            json!({"id":receipt["jobId"],"checks":2}),
        ),
    ] {
        let cli = hub.anima().with("ANIMA_TOKEN", token).run(command).await;
        assert_eq!(cli.code, 4);
        assert_eq!(cli.stdout, "");
        let error: Value = serde_json::from_str(&cli.stderr).unwrap();
        assert_eq!(error["error"]["code"], "UNAUTHENTICATED");
        let mcp = session.call(tool, input).await;
        assert!(refused(&mcp).contains("no longer accepts"));
        assert!(mcp.get("structuredContent").is_none());
        for private in [
            token,
            text(receipt, "jobId"),
            text(receipt, "applicationId"),
        ] {
            assert!(!cli.stderr.contains(private));
            assert!(!mcp.to_string().contains(private));
        }
    }
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn h127_connected_recovery_follows_two_approved_installs_and_stops_on_revocation(
    pool: PgPool,
) {
    let clock = Arc::new(Steps::new());
    let hub = RealHub::with_clock(pool.clone(), clock.clone()).await;
    let login = clock.login(&pool, &hub).await;
    let devices = fleet(&hub, &login).await;
    let a = Worker::enrol(&hub, &login, &devices[0], clock.as_ref()).await;
    let b = Worker::enrol(&hub, &login, &devices[1], clock.as_ref()).await;
    let (id, token) = clock
        .key(&hub, &login, ("requester", "HOSTING_REQUEST"))
        .await;
    let (_, sibling) = clock
        .key(&hub, &login, ("sibling", "HOSTING_REQUEST"))
        .await;
    let requests = prepare(&hub, &token, &devices).await;
    let count = sqlx::query_scalar::<_, i64>("select count(*) from jobs.jobs")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(count, 0);
    let browser = clock.browser(&hub).await;
    let first = clock.approve(&browser, &requests[0]).await;
    let second = clock.approve(&browser, &requests[1]).await;
    assert_ne!(first["applicationId"], second["applicationId"]);
    assert_ne!(first["jobId"], second["jobId"]);
    a.settle(&b, &first, "healthy").await;
    b.settle(&a, &second, "unhealthy").await;
    let (_, remover) = clock
        .key(&hub, &login, ("remover", "HOSTING_ROUTE_REMOVAL_REQUEST"))
        .await;
    removal::remove_one(
        &pool,
        (&hub, &remover),
        (&clock, &browser),
        [&first, &second],
    )
    .await;
    let counts: (i64, i64) = sqlx::query_as(
        "select (select count(*) from jobs.jobs), (select count(*) from jobs.application_files)",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(counts, (2, 0));

    let desk = Desk::on(hub.anima());
    desk.save_permissions(&hub.origin, &json!({"read":"allow"}));
    let (mut session, _) = desk.start_at(&hub.origin, &token, &["--read-only"]).await;
    let (mut foreign, _) = desk.start_at(&hub.origin, &sibling, &["--read-only"]).await;
    rediscover(&hub, &token, &mut session, &[&second, &first]).await;
    rediscover(&hub, &sibling, &mut foreign, &[]).await;
    for (receipt, health, other) in [
        (&first, "healthy", &devices[1]),
        (&second, "unhealthy", &devices[0]),
    ] {
        check((&hub, &token), &mut session, receipt, health).await;
        assert_eq!(
            recover((&hub, &token), &mut session, receipt, other).await,
            json!([])
        );
        assert_eq!(
            recover(
                (&hub, &sibling),
                &mut foreign,
                receipt,
                text(receipt, "deviceId")
            )
            .await,
            json!([])
        );
    }
    foreign.finish().await;
    let result = hub
        .data(
            &login,
            "mutation($id: ID!) { revokeApiKey(id: $id) }",
            json!({"id":id}),
        )
        .await;
    assert_eq!(result["revokeApiKey"], id);
    for receipt in [&first, &second] {
        revoked(&hub, &token, &mut session, receipt).await;
    }
    session.finish().await;
}
