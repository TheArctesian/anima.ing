//! H136. Two waiting routes on the settled applications. No DNS or listener.
use anima_hub::clock::Clock;
use reqwest::RequestBuilder;
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

use super::{Desk, RealHub, Steps, approval::browser_data, text};

const NAME: &str = "vault.apps.example.net";
const REVIEW: &str = "query($id: ID!) {
    hostingRouteRemovalReview(id: $id) {
        request { id revision state } reviewDigest
        target { routeId name applicationId deviceId waitsFor }
    }
}";
const APPROVE: &str = "mutation($input: HostingRouteRemovalApproval!) {
    approveHostingRouteRemoval(input: $input) { id state receipt { routeId removedAt } }
}";

async fn seed(pool: &PgPool, clock: &Steps, app: &Value, (name, port): (&str, i32)) -> String {
    let id = Uuid::new_v4().to_string();
    sqlx::query(
        "insert into routes.route (id, name, application_id, device_id, port, token, access, created_at)
         values ($1::text::uuid, $2, $3::text::uuid, $4::text::uuid, $5, repeat('a', 64), 'private', $6)",
    )
        .bind(&id)
        .bind(name)
        .bind(text(app,"applicationId"))
        .bind(text(app,"deviceId"))
        .bind(port)
        .bind(clock.now())
        .execute(pool).await.unwrap();
    id
}

async fn bindings(pool: &PgPool) -> Vec<(String, String)> {
    sqlx::query_as(
        "select application_id::text, device_id::text from jobs.application_machines
         order by application_id",
    )
    .fetch_all(pool)
    .await
    .unwrap()
}

async fn waiting_record(pool: &PgPool, id: &str) -> String {
    sqlx::query_scalar(
        "select row_to_json(r)::text from routes.route r
        where id=$1::text::uuid and proof='waiting' and not machine_consent and checked_at is null",
    )
    .bind(id)
    .fetch_one(pool)
    .await
    .unwrap()
}

async fn request(hub: &RealHub, token: &str, id: &str, app: &Value) -> Value {
    let cli = hub
        .anima()
        .with("ANIMA_TOKEN", token)
        .run(&[
            "route",
            "remove",
            "--request",
            id,
            "--name",
            NAME,
            "--application",
            text(app, "applicationId"),
            "--device",
            text(app, "deviceId"),
            "--no-input",
            "--json",
        ])
        .await;
    assert_eq!(cli.code, 0, "{cli:?}");
    let request = cli.json();
    assert_eq!(request["state"], "PENDING_REVIEW");
    assert!(request["receipt"].is_null());
    request
}

async fn approve(
    (clock, browser): (&Steps, &RequestBuilder),
    request: &Value,
    route: &str,
    app: &Value,
) -> Value {
    let result = browser_data(browser, REVIEW, json!({"id":request["id"]})).await;
    let review = &result["hostingRouteRemovalReview"];
    assert_eq!(
        review["request"],
        json!({"id":request["id"],"revision":request["revision"],"state":"PENDING_REVIEW"})
    );
    assert_eq!(
        review["target"],
        json!({"routeId":route,"name":NAME,"applicationId":app["applicationId"],
        "deviceId":app["deviceId"],"waitsFor":"PROOF"})
    );
    let variables = json!({"input":{"id":request["id"],"revision":request["revision"],
        "reviewDigest":review["reviewDigest"],"totpCode":clock.next()}});
    let answer = browser_data(browser, APPROVE, variables.clone()).await;
    let removed = &answer["approveHostingRouteRemoval"];
    assert_eq!(removed["id"], request["id"]);
    assert_eq!(removed["state"], "REMOVED");
    assert_eq!(removed["receipt"]["routeId"], route);
    assert_eq!(browser_data(browser, APPROVE, variables).await, answer);
    removed["receipt"].clone()
}

async fn recover((hub, token): (&RealHub, &str), id: &str, receipt: &Value) {
    let cli = hub
        .anima()
        .with("ANIMA_TOKEN", token)
        .run(&["route", "remove", "--status", id, "--json"])
        .await;
    assert_eq!(cli.code, 0, "{cli:?}");
    assert_eq!(&cli.json()["receipt"], receipt);
    let desk = Desk::on(hub.anima());
    desk.save_permissions(&hub.origin, &json!({"read":"allow"}));
    let (mut session, _) = desk.start_at(&hub.origin, token, &["--read-only"]).await;
    let status = session
        .call("anima_route_remove_status", json!({"id":id,"watch":true}))
        .await;
    assert_eq!(status["structuredContent"]["request"], cli.json());
    assert_eq!(status["structuredContent"]["terminal"], true);
    session.finish().await;
}

async fn prepare(
    (hub, token): (&RealHub, &str),
    pool: &PgPool,
    [chosen, peer]: [&str; 2],
    first: &Value,
) -> (Value, String) {
    let original = waiting_record(pool, chosen).await;
    let before = waiting_record(pool, peer).await;
    let pending = request(hub, token, chosen, first).await;
    assert!(
        waiting_record(pool, chosen).await == original,
        "preparation changed the requested route"
    );
    assert!(
        waiting_record(pool, peer).await == before,
        "preparation changed the peer route"
    );
    (pending, before)
}

pub(super) async fn remove_one(
    pool: &PgPool,
    requester: (&RealHub, &str),
    (clock, browser): (&Steps, &RequestBuilder),
    [first, second]: [&Value; 2],
) {
    let mut applications = [first, second].map(|app| {
        (
            text(app, "applicationId").to_owned(),
            text(app, "deviceId").to_owned(),
        )
    });
    applications.sort_unstable();
    assert_eq!(bindings(pool).await, applications);
    let chosen = seed(pool, clock, first, (NAME, 8222)).await;
    let peer = seed(pool, clock, second, ("kuma.apps.example.net", 3001)).await;
    let (pending, before) = prepare(requester, pool, [&chosen, &peer], first).await;
    let receipt = approve((clock, browser), &pending, &chosen, first).await;
    recover(requester, text(&pending, "id"), &receipt).await;

    let remaining: Vec<String> = sqlx::query_scalar("select id::text from routes.route")
        .fetch_all(pool)
        .await
        .unwrap();
    assert_eq!(remaining.as_slice(), std::slice::from_ref(&peer));
    assert!(
        waiting_record(pool, &peer).await == before,
        "the peer route changed"
    );
    assert_eq!(bindings(pool).await, applications);
}
