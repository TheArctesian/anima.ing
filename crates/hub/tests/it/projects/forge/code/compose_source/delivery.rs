//! H178 model: revalidate a sealed Compose handoff where work is queued and files are released.
//!
//! These tests exercise a model, not a production check. The fixture `hosting_delivery.sql`
//! adds a candidate receipt, a handoff mark and a candidate check. Triggers attach that check
//! to the real queue transaction and the real one-use file release of the H86 operator path.
//! The tests then read only Hub tables and K10 answers: job rows, sealed files, bindings, audit
//! entries, claims and `SECRET_REFUSED`.
//!
//! Assumptions of the model: the receipt row stands in for an H65 receipt with the H85 and
//! H86 pins and for the stamp of the job (the H65 tests prove the browser confirmation and the
//! fresh code); the operator queue stands in for the handoff executor; the test keeps the model
//! clock equal to the Hub clock; the check takes no lock; one Hub runs, with no older writer,
//! supervisor or restore beside it; the daemon and its enrollment are synthetic; a refused
//! queue answers `INTERNAL` and a refused release keeps the sealed rows (the proposed check
//! answers `CONFLICT` and deletes them).
//!
//! The triggers depend on two details of the Hub: the release is the statement
//! `DELETE ... RETURNING sealed` (matched with `current_query() ilike '%returning sealed%'`,
//! `store/application_files.rs` `take`), and the enqueue inserts the Compose file after the
//! job and its stamps (`application_apply/prepare.rs`). If either changes, change or delete the
//! model. Delete this module and the fixture when the reviewed executor and release check land
//! with their own tests (T2 and T3 of docs/research/hosting/h178-delivery-revalidation.md).

mod queue;
mod release;

use anima_hub::clock::Clock as _;
use axum::{
    body::Body,
    http::{Request, StatusCode, header},
};
use chrono::{DateTime, TimeDelta, Utc};
use sqlx::PgPool;
use uuid::Uuid;

use super::{COMPOSE, ENVIRONMENT, Forge, PVE_01, QUEUE, Value, file, forge, json, sha, stage};
use crate::daemon::harness::{DOCKER_HOST, Daemons, PERMITTED};

const ISSUE_KEY: &str = "mutation($input: ApiKeyInput!) { createApiKey(input: $input) { secret } }";
const ENROL: &str = "mutation($id: ID!) { enrolDaemon(deviceId: $id) { code } }";

struct Fixture {
    forge: Forge,
    daemons: Daemons,
    token: String,
    requester: Uuid,
}

impl Fixture {
    async fn new(pool: &PgPool) -> Self {
        let daemons = Daemons::new(pool).await;
        let token = daemons.token_for(PVE_01).await;
        let forge = forge(pool).await;
        let input = json!({ "input": { "name": "handoff-requester", "scope": "WRITE",
            "madeFor": "AGENT", "expiresAt": daemons.clock.now() + TimeDelta::days(1),
            "permissions": ["HOSTING_REQUEST"] } });
        let issued = forge.kit.post(ISSUE_KEY, input).await;
        assert!(
            issued["data"]["createApiKey"]["secret"].is_string(),
            "{issued}"
        );
        let requester = sqlx::query_scalar(
            "SELECT id FROM access.api_tokens WHERE 'HOSTING_REQUEST' = ANY(permissions)",
        )
        .fetch_one(pool)
        .await
        .unwrap();
        Self {
            forge,
            daemons,
            token,
            requester,
        }
    }

    fn pool(&self) -> &PgPool {
        &self.forge.kit.pool
    }

    /// The pins that the confirmed receipt sealed for a fresh application, valid for five minutes.
    async fn receipt(&self, sealed_at: DateTime<Utc>) -> Uuid {
        let application = Uuid::now_v7();
        let made = sqlx::query(
            "INSERT INTO h178.receipts (application_id, operator_id, requester_id, device_id,
                 device_revision, enrollment, repository_id, branch, commit_sha, path,
                 file_sha256, environment_sha256, sealed_at, expires_at)
             SELECT $1, t.operator_id, t.id, d.id, d.updated_at, m.threshold_enrollment_generation,
                    $3::uuid, 'main', $4, 'deploy/compose.yaml',
                    encode(sha256(convert_to($5, 'UTF8')), 'hex'),
                    encode(sha256(convert_to($6, 'UTF8')), 'hex'), $7, $7 + interval '5 minutes'
             FROM access.api_tokens t, devices.devices d
             JOIN metrics.daemons m ON m.device_id = d.id
             WHERE t.id = $2 AND d.id = $8::uuid",
        )
        .bind(application)
        .bind(self.requester)
        .bind(&self.forge.repository)
        .bind(sha(7))
        .bind(COMPOSE)
        .bind(ENVIRONMENT)
        .bind(sealed_at)
        .bind(PVE_01)
        .execute(self.pool())
        .await
        .unwrap();
        assert_eq!(made.rows_affected(), 1);
        application
    }

    /// Sets the model clock to the Hub time of the next delivery step and clears the last reason.
    async fn deliver_at(&self, now: DateTime<Utc>) {
        sqlx::query("UPDATE h178.clock SET now = $1")
            .bind(now)
            .execute(self.pool())
            .await
            .unwrap();
        sqlx::query("SELECT setval('h178.last_refusal', 1, false)")
            .execute(self.pool())
            .await
            .unwrap();
    }

    /// The operator path stands in for the executor: it reads the pinned branch again.
    async fn queue(&self, application: Uuid, environment: &str) -> Value {
        self.deliver_at(self.forge.clock.now()).await;
        let input = json!({ "input": { "applicationId": application, "deviceId": PVE_01,
            "repository": self.forge.repository, "path": "deploy/compose.yaml", "ref": "main",
            "follow": "PINNED", "environmentFile": environment } });
        self.forge.kit.post(QUEUE, input).await
    }

    async fn refusal(&self) -> Option<String> {
        sqlx::query_scalar(
            "SELECT CASE WHEN is_called THEN (h178.reasons())[last_value] END
             FROM h178.last_refusal",
        )
        .fetch_one(self.pool())
        .await
        .unwrap()
    }

    async fn post(&self, token: &str, route: &str, value: &Value) -> (StatusCode, Value) {
        let request = Request::post(format!("/work/v1/{route}"))
            .header(header::CONTENT_TYPE, "application/json")
            .header(header::AUTHORIZATION, format!("Bearer {token}"))
            .body(Body::from(value.to_string()))
            .unwrap();
        let (status, body) = self.daemons.send(request, PERMITTED).await;
        (status, serde_json::from_str(&body).unwrap_or(Value::Null))
    }

    async fn claim(&self, token: &str) -> (StatusCode, Value) {
        let claim = json!({
            "device": PVE_01, "switch": "off", "applications": "on", "types": ["application_apply"],
            "kinds": ["host"], "os": "linux", "architecture": "x86_64",
            "free": {"slots":0,"memoryBytes":0,"diskBytes":0}, "holds": [], "unclean": false,
        });
        self.post(token, "claim", &claim).await
    }

    /// Claims the queued apply and reports `preparing`, the state in which files are released.
    async fn preparing(&self) -> Value {
        let (status, item) = self.claim(&self.token).await;
        assert_eq!(status, StatusCode::OK, "{item}");
        self.report_preparing(&item).await;
        item
    }

    async fn report_preparing(&self, item: &Value) {
        let report = json!({"id":item["id"],"attempt":item["attempt"],"state":"preparing",
            "result":null});
        let answer = self.post(&self.token, "report", &report).await;
        assert_eq!(answer.0, StatusCode::OK, "{answer:?}");
    }

    async fn release(&self, token: &str, item: &Value, purpose: &str) -> (StatusCode, Value) {
        self.deliver_at(self.daemons.clock.now()).await;
        let asked = json!({"id":item["id"],"attempt":item["attempt"],"purpose":purpose});
        self.post(token, "secret", &asked).await
    }

    async fn replace_enrollment(&self) -> String {
        let code = self.forge.kit.post(ENROL, json!({"id": PVE_01})).await;
        let code = code["data"]["enrolDaemon"]["code"]
            .as_str()
            .unwrap_or_else(|| panic!("{code}"));
        self.daemons.enrolled(code).await["token"]
            .as_str()
            .unwrap()
            .to_owned()
    }

    /// Counts that a refused delivery leaves: jobs, sealed files, bindings, releases, queue audit.
    async fn custody(&self, application: Uuid) -> [i64; 5] {
        let counts: (i64, i64, i64, i64, i64) = sqlx::query_as(
            "SELECT (SELECT count(*) FROM jobs.jobs),
                    (SELECT count(*) FROM jobs.application_files),
                    (SELECT count(*) FROM jobs.application_machines WHERE application_id = $1),
                    (SELECT count(*) FROM events.audit_log WHERE action = 'fetch'),
                    (SELECT count(*) FROM events.audit_log WHERE target_type = 'job'
                       AND action <> 'fetch')",
        )
        .bind(application)
        .fetch_one(self.pool())
        .await
        .unwrap();
        [counts.0, counts.1, counts.2, counts.3, counts.4]
    }

    async fn nothing_queued(&self, application: Uuid, queued: &Value, daemon: &str) {
        assert_eq!(
            queued["errors"][0]["extensions"]["code"], "INTERNAL",
            "{queued}"
        );
        assert_eq!(self.custody(application).await, [0, 0, 0, 0, 0]);
        assert_eq!(self.claim(daemon).await.0, StatusCode::NO_CONTENT);
    }
}
