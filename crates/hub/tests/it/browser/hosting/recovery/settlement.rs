//! H127 connects an approved catalogue request to a simulated signed worker settlement.

use anima_hub::engine::sealing_keys::hex;
use axum::{
    Router,
    body::Body,
    http::{Request, StatusCode, header},
};
use daemon_core::wire::{COMPOSE_FILE, ENVIRONMENT_FILE};
use sha2::{Digest, Sha256};

use super::{
    Hub, PUBLIC, PgPool, RECOVER, TARGET, TimeDelta, Value, approval, browser_hub, code, enrol,
    json, key, operator_cookie, page, post, prepare_using, read, signed_in, start,
};
use crate::daemon::harness::{Daemons, PERMITTED, PVE_01};

const APPROVAL_DELAY: TimeDelta = TimeDelta::seconds(60);

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../../fixtures", scripts("devices"))
)]
async fn h127_an_approved_install_settles_and_recovers_its_exact_receipt(pool: PgPool) {
    // The daemon harness resets the fixture operator, so set up TOTP afterward.
    let daemons = Daemons::served(&pool, start()).await;
    let (holder, other) = (
        daemons.token_for(TARGET).await,
        daemons.token_for(PVE_01).await,
    );
    let secret = enrol(&pool).await;
    let hub = Hub::new(&pool, start());
    let login = signed_in(&hub, &code(&secret, start())).await;
    let requester = key(&hub, &login, "requester", &["HOSTING_REQUEST"]).await;
    let sibling = key(&hub, &login, "sibling", &["HOSTING_REQUEST"]).await;
    let request = prepare_using(&hub, &requester.secret).await;

    let now = start() + APPROVAL_DELAY;
    let cookie = operator_cookie(&pool, &code(&secret, now - TimeDelta::seconds(30))).await;
    let headers = [("origin", PUBLIC), ("cookie", cookie.as_str())];
    let browser = browser_hub(&pool, now);
    let fresh = code(&secret, now);
    let approved = approval(&browser, &headers, &request, &fresh).await;
    let receipt = &approved["data"]["approveHostingRequest"];
    assert_eq!(receipt["state"], "QUEUED", "{approved}");
    assert_eq!(receipt["id"], request["id"]);
    assert_eq!(receipt["jobState"], "QUEUED");
    assert_eq!(
        approval(&browser, &headers, &request, &fresh).await,
        approved
    );

    daemons.clock.advance(now - start());
    settle(&daemons, (&holder, &other), receipt).await;
    let hub = Hub::new(&pool, now);
    recover_exact(
        &hub,
        (&requester.secret, &sibling.secret),
        (&browser, &headers),
        receipt,
    )
    .await;
    let counts: (i64, i64) = sqlx::query_as(
        "select (select count(*) from jobs.jobs), (select count(*) from jobs.application_files)",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(counts, (1, 0));
}

async fn recover_exact(
    hub: &Hub,
    (requester, sibling): (&str, &str),
    (browser, headers): (&Router, &[(&str, &str)]),
    receipt: &Value,
) {
    let watched = hub.post(
        Some(requester),
        "query($id: ID!) { hostingRequest(id: $id) { jobId applicationId deviceId state jobState } }",
        json!({"id": receipt["id"]}),
    ).await;
    assert_eq!(
        watched["data"]["hostingRequest"],
        json!({
            "jobId": receipt["jobId"], "applicationId": receipt["applicationId"],
            "deviceId": TARGET, "state": "QUEUED", "jobState": "DONE",
        })
    );
    let exact = json!({
        "source": "HANDOFF", "state": "DONE", "deviceId": TARGET,
        "applicationId": receipt["applicationId"],
    });
    let result = read(hub, requester, exact.clone()).await;
    let rows = page(&result)["rows"].as_array().unwrap();
    assert_eq!(rows.len(), 1);
    let row = &rows[0];
    let expected = json!({
        "requestId": receipt["id"], "operationId": receipt["jobId"],
        "applicationId": receipt["applicationId"], "deviceId": TARGET,
        "queuedAt": (start() + APPROVAL_DELAY).to_rfc3339(),
        "source": "HANDOFF", "state": "DONE",
        "observedHealth": "HEALTHY", "failure": null,
    });
    assert_eq!(row, &expected);

    let wrong = json!({"source": "HANDOFF", "state": "DONE", "deviceId": PVE_01});
    assert_eq!(page(&read(hub, requester, wrong).await)["rows"], json!([]));
    assert_eq!(
        page(&read(hub, sibling, exact.clone()).await)["rows"],
        json!([])
    );
    let browser_read = post(browser, headers, RECOVER, json!({"input": exact}))
        .await
        .json();
    assert_eq!(page(&browser_read), page(&result));
}

async fn claim_install(daemons: &Daemons, (holder, other): (&str, &str), receipt: &Value) -> Value {
    let claim = |device| {
        json!({
            "device": device, "switch": "off", "applications": "on",
            "types": ["application_apply"], "kinds": ["host"], "os": "linux",
            "architecture": "x86_64", "free": {"slots": 0, "memoryBytes": 0, "diskBytes": 0},
            "holds": [], "unclean": false,
        })
    };
    let foreign = signed(daemons, "claim", other, claim(PVE_01)).await;
    assert_eq!(foreign.0, StatusCode::NO_CONTENT);
    let (status, item) = signed(daemons, "claim", holder, claim(TARGET)).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(item["id"], receipt["jobId"]);
    assert_eq!(item["parameters"]["application"], receipt["applicationId"]);
    assert_eq!(item["attempt"], 1);
    assert_eq!(item["secrets"], json!([COMPOSE_FILE, ENVIRONMENT_FILE]));
    item
}

async fn settle(daemons: &Daemons, (holder, other): (&str, &str), receipt: &Value) {
    let item = claim_install(daemons, (holder, other), receipt).await;
    let report = |state, result| {
        json!({
            "id": item["id"], "attempt": item["attempt"], "state": state, "result": result,
        })
    };
    let preparing = report("preparing", Value::Null);
    let denied = signed(daemons, "report", other, preparing.clone()).await;
    assert_eq!(
        denied,
        (StatusCode::CONFLICT, json!({"error": "NOT_HOLDER"}))
    );
    assert_eq!(
        signed(daemons, "report", holder, preparing).await.0,
        StatusCode::OK
    );

    release_files(daemons, (holder, other), &item).await;
    for state in ["running", "finishing"] {
        assert_eq!(
            signed(daemons, "report", holder, report(state, Value::Null))
                .await
                .0,
            StatusCode::OK
        );
    }
    let done = report(
        "done",
        json!({
            "outcome": "succeeded", "cause": null, "seconds": 1, "health": "healthy",
            "cleanup": {"isolation": "none", "checkout": "none", "secrets": "none", "keychain": "none"},
        }),
    );
    let accepted = signed(daemons, "report", holder, done.clone()).await;
    assert_eq!(accepted.0, StatusCode::OK);
    // A fresh transport signature over the same terminal report exercises job replay.
    assert_eq!(signed(daemons, "report", holder, done).await, accepted);
}

async fn release_files(daemons: &Daemons, (holder, other): (&str, &str), item: &Value) {
    for (purpose, field) in [
        (COMPOSE_FILE, "fileSha256"),
        (ENVIRONMENT_FILE, "environmentSha256"),
    ] {
        let fetch = json!({"id": item["id"], "attempt": item["attempt"], "purpose": purpose});
        let refused = (StatusCode::CONFLICT, json!({"error": "SECRET_REFUSED"}));
        assert_eq!(
            signed(daemons, "secret", other, fetch.clone()).await,
            refused
        );
        let (status, released) = signed(daemons, "secret", holder, fetch.clone()).await;
        assert_eq!(status, StatusCode::OK);
        let bytes = released["value"].as_str().unwrap().as_bytes();
        assert_eq!(item["parameters"][field], hex(&Sha256::digest(bytes)));
        assert_eq!(signed(daemons, "secret", holder, fetch).await, refused);
    }
}

async fn signed(daemons: &Daemons, route: &str, bearer: &str, value: Value) -> (StatusCode, Value) {
    let request = Request::post(format!("/work/v1/{route}"))
        .header(header::AUTHORIZATION, format!("Bearer {bearer}"))
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(value.to_string()))
        .unwrap();
    let (status, body) = daemons.send(request, PERMITTED).await;
    (status, serde_json::from_str(&body).unwrap_or(Value::Null))
}
