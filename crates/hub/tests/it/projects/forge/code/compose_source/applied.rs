//! H87 exact transport verification using a synthetic repository and signed K10 reports.

mod continuity;
mod fences;
mod witness;

use anima_hub::clock::Clock as _;
use axum::{
    body::Body,
    http::{Request, StatusCode, header},
};
use chrono::TimeDelta;
use sqlx::PgPool;

use super::{
    COMPOSE, ENVIRONMENT, Forge, PVE_01, QUEUE, application, file, forge, json, queue, sha, stage,
};
use crate::daemon::harness::{DOCKER_HOST, Daemons, PERMITTED};
use serde_json::Value;

const READ: &str = "query($app: ID!, $device: ID!) {
  applicationAppliedSource(applicationId: $app, deviceId: $device) { commit settledAt }
}";

struct Fixture {
    forge: Forge,
    daemons: Daemons,
    token: String,
}

impl Fixture {
    async fn new(pool: &PgPool) -> Self {
        let daemons = Daemons::new(pool).await;
        let token = daemons.token_for(PVE_01).await;
        let forge = forge(pool).await;
        Self {
            forge,
            daemons,
            token,
        }
    }

    async fn post(&self, route: &str, value: Value) -> (StatusCode, Value) {
        self.post_bytes(route, value.to_string()).await
    }

    async fn post_bytes(&self, route: &str, body: String) -> (StatusCode, Value) {
        let req = Request::post(format!("/work/v1/{route}"))
            .header(header::CONTENT_TYPE, "application/json")
            .header(header::AUTHORIZATION, format!("Bearer {}", self.token))
            .body(Body::from(body))
            .unwrap();
        let (status, body) = self.daemons.send(req, PERMITTED).await;
        (status, serde_json::from_str(&body).unwrap_or(Value::Null))
    }

    async fn read(&self, app: &str, device: &str, token: Option<&str>) -> Value {
        let token = token.unwrap_or(&self.forge.kit.token);
        let response = self
            .forge
            .kit
            .hub
            .post(Some(token), READ, json!({"app": app, "device": device}))
            .await;
        assert!(response.get("errors").is_none(), "{response}");
        response["data"]["applicationAppliedSource"].clone()
    }

    async fn start(&self, kind: &str) -> Value {
        self.start_with_configuration(kind, false).await
    }

    async fn start_with_configuration(&self, kind: &str, configuration: bool) -> Value {
        let item = self.claim(kind, configuration).await;
        self.advance_to_finishing(kind, &item).await;
        item
    }

    async fn claim(&self, kind: &str, configuration: bool) -> Value {
        let mut claim = json!({
            "device": PVE_01, "switch": "off", "applications": "on", "types": [kind],
            "kinds": ["host"], "os": "linux", "architecture": "x86_64",
            "free": {"slots":0,"memoryBytes":0,"diskBytes":0}, "holds": [], "unclean": false,
        });
        if configuration {
            claim["applicationConfigurationV1"] = json!(true);
        }
        let (status, item) = self.post("claim", claim).await;
        assert_eq!(status, StatusCode::OK, "{item}");
        assert_eq!(item["type"], kind);
        assert!(item["parameters"].get("repository").is_none());
        assert!(item["parameters"].get("commitSha").is_none());
        assert_eq!(
            item.get("applicationConfigurationV1")
                .and_then(Value::as_bool),
            configuration.then_some(true)
        );
        item
    }

    async fn advance_to_finishing(&self, kind: &str, item: &Value) {
        let preparing = self
            .post("report", report(item, "preparing", &Value::Null))
            .await;
        assert_eq!(preparing.0, StatusCode::OK, "{preparing:?}");
        if kind == "application_apply" {
            let (status, read) = self
                .post(
                    "secret",
                    json!({
                        "id": item["id"], "attempt": item["attempt"], "purpose": "compose_file",
                    }),
                )
                .await;
            assert_eq!(status, StatusCode::OK, "{read}");
            assert_eq!(read["value"], COMPOSE);
        }
        for phase in ["running", "finishing"] {
            let answer = self.post("report", report(item, phase, &Value::Null)).await;
            assert_eq!(answer.0, StatusCode::OK, "{answer:?}");
        }
    }

    async fn done(&self, item: &Value) -> Value {
        let report = done(item);
        let result = self.post("report", report.clone()).await;
        assert_eq!(result.0, StatusCode::OK, "{result:?}");
        report
    }

    async fn read_key(&self) -> String {
        let result = self.forge.kit.post("mutation($input: ApiKeyInput!) { createApiKey(input: $input) { secret } }", json!({
            "input": {"name": "applied-source-reader", "scope":"READ", "madeFor":"AGENT", "expiresAt":"2030-06-01T00:00:00Z"}
        })).await;
        result["data"]["createApiKey"]["secret"]
            .as_str()
            .unwrap_or_else(|| panic!("{result}"))
            .to_owned()
    }
}

fn report(item: &Value, state: &str, result: &Value) -> Value {
    json!({"id":item["id"],"attempt":item["attempt"],"state":state,"result":result})
}

fn done(item: &Value) -> Value {
    let mut result = json!({"outcome":"succeeded","cause":null,"seconds":7,"health":"healthy",
        "cleanup":{"isolation":"none","checkout":"none","secrets":"none","keychain":"none"}});
    if item["type"] == "application_back" {
        result["dataNotRestored"] = json!(false);
    }
    report(item, "done", &result)
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../../../fixtures", scripts("devices"))
)]
async fn h87_only_the_current_exact_repository_apply_publishes_source(pool: PgPool) {
    let fixture = Fixture::new(&pool).await;
    let forge = &fixture.forge;
    stage(forge, &sha(7), COMPOSE);
    let app = application(&queue(forge, "main", "PINNED").await);
    let key = fixture.read_key().await;
    assert!(fixture.read(&app, PVE_01, Some(&key)).await.is_null());
    let item = fixture.start("application_apply").await;
    let terminal = fixture.done(&item).await;
    let first = fixture.read(&app, PVE_01, Some(&key)).await;
    assert_eq!(first["commit"], sha(7));
    assert!(first["settledAt"].is_string());
    assert!(fixture.read(&app, DOCKER_HOST, Some(&key)).await.is_null());
    change_path(&pool, &app, "different/compose.yaml").await;
    assert!(fixture.read(&app, PVE_01, Some(&key)).await.is_null());
    change_path(&pool, &app, "deploy/compose.yaml").await;
    assert_eq!(fixture.read(&app, PVE_01, Some(&key)).await, first);

    let queued = forge
        .kit
        .post(
            QUEUE,
            json!({"input": {"applicationId":app, "deviceId":PVE_01,
        "repository":forge.repository,"path":"deploy/compose.yaml","ref":sha(8),"follow":"PINNED",
        "environmentFile": ENVIRONMENT}}),
        )
        .await;
    assert_eq!(application(&queued), app);
    assert_eq!(fixture.read(&app, PVE_01, None).await, first);
    let newer = fixture
        .start_with_configuration("application_apply", true)
        .await;
    assert!(fixture.read(&app, PVE_01, None).await.is_null());
    let mut both = done(&newer);
    both["applicationConfiguration"] = json!({"services":[{"service":"web","restartPolicy":{"mode":"always","failureLimit":null}}]});
    let result = fixture.post("report", both).await;
    assert_eq!(result.0, StatusCode::OK, "{result:?}");
    let settings = forge.kit.post("query($app: ID!, $device: ID!) { managedApplicationConfig(applicationId:$app, deviceId:$device) { state } }", json!({"app":app,"device":PVE_01})).await;
    assert_eq!(
        settings["data"]["managedApplicationConfig"]["state"], "RECORDED",
        "{settings}"
    );
    let replay = fixture.post("report", terminal).await;
    assert_eq!(replay.0, StatusCode::OK, "{replay:?}");
    assert_eq!(fixture.read(&app, PVE_01, None).await["commit"], sha(8));
    let queued = forge
        .kit
        .post(
            "mutation($app: ID!) { queueApplicationBack(applicationId: $app) { id } }",
            json!({"app":app}),
        )
        .await;
    assert!(
        queued["data"]["queueApplicationBack"]["id"].is_string(),
        "{queued}"
    );
    let back = fixture.start("application_back").await;
    fixture.done(&back).await;
    assert!(fixture.read(&app, PVE_01, None).await.is_null());
}

async fn change_path(pool: &PgPool, app: &str, path: &str) {
    sqlx::query(
        "UPDATE projects.application_sources SET path = $2 WHERE application_id = $1::uuid",
    )
    .bind(app)
    .bind(path)
    .execute(pool)
    .await
    .unwrap();
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../../../fixtures", scripts("devices"))
)]
async fn h87_same_basename_and_replaced_enrollment_cannot_prove_source(pool: PgPool) {
    let fixture = Fixture::new(&pool).await;
    let forge = &fixture.forge;
    stage(forge, &sha(7), COMPOSE);
    forge.ok(
        "/contents/deploy/compose.yaml",
        &file("sibling/compose.yaml", COMPOSE.as_bytes()),
    );
    let app = application(&queue(forge, "main", "PINNED").await);
    let item = fixture.start("application_apply").await;
    fixture.done(&item).await;
    assert!(fixture.read(&app, PVE_01, None).await.is_null());

    stage(forge, &sha(8), COMPOSE);
    let app = application(&queue(forge, "main", "PINNED").await);
    let item = fixture.start("application_apply").await;
    sqlx::query("UPDATE metrics.daemons SET expires_at = $2 WHERE device_id = $1::uuid")
        .bind(PVE_01)
        .bind(fixture.daemons.clock.now() + TimeDelta::seconds(15))
        .execute(&pool)
        .await
        .unwrap();
    fixture.done(&item).await;
    let recorded = fixture.read(&app, PVE_01, None).await;
    assert_eq!(recorded["commit"], sha(8));
    let renewed = fixture.daemons.renewed(&fixture.token).await;
    assert_eq!(fixture.daemons.renew(&renewed).await.0, StatusCode::OK);
    fixture.daemons.clock.advance(TimeDelta::seconds(20));
    forge.clock.advance(20);
    assert_eq!(fixture.read(&app, PVE_01, None).await, recorded);
    let code = forge
        .kit
        .post(
            "mutation($id: ID!) { enrolDaemon(deviceId: $id) { code } }",
            json!({"id":PVE_01}),
        )
        .await;
    fixture
        .daemons
        .enrolled(
            code["data"]["enrolDaemon"]["code"]
                .as_str()
                .unwrap_or_else(|| panic!("{code}")),
        )
        .await;
    assert!(fixture.read(&app, PVE_01, None).await.is_null());
    assert_eq!(
        fixture.post("report", done(&item)).await.0,
        StatusCode::UNAUTHORIZED
    );
}
