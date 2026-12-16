//! H143. Real clients and signed fixture reports, without executing a rollback.
use super::{
    Arc, Desk, PgPool, RealHub, Session, Steps, Value, Worker, fleet, json, prepare, text,
};
use anima_hub::clock::Clock;
use chrono::TimeDelta;

async fn grant(hub: &RealHub, login: &str, clock: &Steps, receipt: &Value) -> String {
    let issue = "mutation($input: ApiKeyInput!) { createApiKey(input:$input) { secret } }";
    let input = json!({"input":{
        "name":receipt["applicationId"],"scope":"WRITE","madeFor":"AGENT",
        "permissions":["APPLICATION_HISTORY"],"expiresAt":clock.now()+TimeDelta::days(2),
        "applicationHistory":[{"applicationId":receipt["applicationId"],
        "deviceId":receipt["deviceId"],"expiresAt":clock.now()+TimeDelta::days(1)}]
    }});
    let result = hub.data(login, issue, input).await;
    text(&result["createApiKey"], "secret").to_owned()
}

async fn page(
    (hub, token): (&RealHub, &str),
    session: &mut Session,
    receipt: &Value,
    after: Option<(&str, &str)>,
) -> (Value, Value) {
    let app = text(receipt, "applicationId");
    let device = text(receipt, "deviceId");
    let mut args = vec![
        "application",
        "history",
        app,
        "--device",
        device,
        "--limit",
        "1",
        "--json",
    ];
    let mut query = json!({"applicationId":app,"deviceId":device,"first":1});
    if let Some((from_cli, from_mcp)) = after {
        args.extend(["--after", from_mcp]);
        query["after"] = json!(from_cli);
    }
    let cli = hub.anima().with("ANIMA_TOKEN", token).run(&args).await;
    assert_eq!(cli.code, 0, "{cli:?}");
    let mut mcp = session.call("anima_application_history", query).await;
    assert_eq!(mcp["isError"], false, "{mcp}");
    let result = cli.json();
    // The Hub seals each cursor independently. Cross-resume to compare its meaning.
    let projection = &mut mcp["structuredContent"];
    let cursor = projection["history"]["pageInfo"]["endCursor"].clone();
    if cursor.is_string() {
        assert!(result["history"]["pageInfo"]["endCursor"].is_string());
        projection["history"]["pageInfo"]["endCursor"] =
            result["history"]["pageInfo"]["endCursor"].clone();
    }
    assert_eq!(*projection, result);
    assert_eq!(result["applicationId"], app);
    assert_eq!(result["deviceId"], device);
    (result.get("history").unwrap().clone(), cursor)
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn h143_connected_history_tracks_only_the_granted_installation(pool: PgPool) {
    let clock = Arc::new(Steps::new());
    let hub = RealHub::with_clock(pool.clone(), clock.clone()).await;
    let login = clock.login(&pool, &hub).await;
    let devices = fleet(&hub, &login).await;
    let a = Worker::enrol(&hub, &login, &devices[0], clock.as_ref()).await;
    let b = Worker::enrol(&hub, &login, &devices[1], clock.as_ref()).await;
    let (_, requester) = clock
        .key(&hub, &login, ("requester", "HOSTING_REQUEST"))
        .await;
    let requests = prepare(&hub, &requester, &devices).await;
    let browser = clock.browser(&hub).await;
    let first = clock.approve(&browser, &requests[0]).await;
    let second = clock.approve(&browser, &requests[1]).await;
    a.settle(&b, &first, "healthy").await;
    b.settle(&a, &second, "healthy").await;
    let token = grant(&hub, &login, &clock, &first).await;
    let sibling = grant(&hub, &login, &clock, &second).await;
    let back = hub
        .data(
            &login,
            "mutation($app:ID!) { queueApplicationBack(applicationId:$app) { id } }",
            json!({"app":first["applicationId"]}),
        )
        .await;
    let id = &back["queueApplicationBack"]["id"];
    assert!(id.is_string());
    a.refuse_back(id, &first["applicationId"]).await;

    let desk = Desk::on(hub.anima());
    desk.save_permissions(&hub.origin, &json!({"read":"allow"}));
    let (mut reader, _) = desk.start_at(&hub.origin, &token, &["--read-only"]).await;
    let (mut other, _) = desk.start_at(&hub.origin, &sibling, &["--read-only"]).await;
    let own = (&hub, token.as_str());
    let foreign = (&hub, sibling.as_str());
    let (latest, from_mcp) = page(own, &mut reader, &first, None).await;
    let row = &latest["nodes"][0];
    assert_eq!(row["kind"], "BACK", "{latest}");
    assert_eq!(row["state"], "FAILED");
    assert_eq!(row["reason"], "limit_disk");
    assert!(text(row, "id").starts_with("ah82_"));
    assert!(!latest.to_string().contains(id.as_str().unwrap()));
    let fields = ["id", "kind", "state", "reason", "queuedAt", "endedAt"];
    assert_eq!(row.as_object().unwrap().len(), fields.len());
    for field in fields {
        assert!(row.get(field).is_some(), "{field}");
    }
    assert_eq!(latest["pageInfo"]["hasNextPage"], true);
    let after = Some((
        text(&latest["pageInfo"], "endCursor"),
        from_mcp.as_str().unwrap(),
    ));
    let (previous, _) = page(own, &mut reader, &first, after).await;
    assert_eq!(previous["nodes"][0]["kind"], "INSTALL");
    assert_eq!(previous["pageInfo"]["hasNextPage"], false);
    assert_eq!(page(foreign, &mut other, &first, None).await.0, Value::Null);
    assert_eq!(page(own, &mut reader, &second, None).await.0, Value::Null);

    // Simulate replacement of just the first installation while both MCP clients remain open.
    let changed = sqlx::query("UPDATE jobs.application_machines SET history_generation=gen_random_uuid() WHERE device_id=$1::text::uuid")
        .bind(text(&first,"deviceId")).execute(&pool).await.unwrap();
    assert_eq!(changed.rows_affected(), 1);
    for cursor in [None, after] {
        assert_eq!(page(own, &mut reader, &first, cursor).await.0, Value::Null);
    }
    let (unaffected, _) = page(foreign, &mut other, &second, None).await;
    assert_eq!(unaffected["nodes"][0]["kind"], "INSTALL");
    reader.finish().await;
    other.finish().await;
}
