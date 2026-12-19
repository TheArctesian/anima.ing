use anima_hub::fleet::credentials::Secret;
use chrono::TimeDelta;
use serde_json::{Value, json};
use uuid::Uuid;

use super::Work;
use crate::{daemon::harness::DOCKER_HOST, hub::test_vault};

pub(super) const COMPOSE: &str = "disposable Compose input";

pub(super) struct RequestRow {
    pub(super) id: Uuid,
    application: Uuid,
    digest: String,
}

impl RequestRow {
    pub(super) async fn new(work: &Work) -> Self {
        let fixture = Self {
            id: Uuid::now_v7(),
            application: Uuid::now_v7(),
            digest: "a".repeat(64),
        };
        sqlx::query(
            "INSERT INTO hosting.catalogue_override_requests
                (id, operator_id, requester_id, idempotency_key, proposal_digest, application_id,
                 device_id, revision, intent, projection, created_at, expires_at)
             SELECT $1, token.operator_id, token.id, $1, decode($3, 'hex'), $2, d.id, 1,
                    jsonb_build_object('entryId', 'vaultwarden', 'recipeRevision', 'disposable',
                         'digest', $3, 'deviceRevision', d.updated_at),
                    '{}', $5, $5 + interval '2 minutes'
             FROM access.api_tokens token CROSS JOIN devices.devices d
             WHERE token.kind = 'login' AND d.id = $4::uuid
             ORDER BY token.id LIMIT 1",
        )
        .bind(fixture.id)
        .bind(fixture.application)
        .bind(&fixture.digest)
        .bind(DOCKER_HOST)
        .bind(work.now())
        .execute(&work.pool)
        .await
        .unwrap();
        fixture
    }

    pub(super) async fn probe(&self, work: &Work, sequence: i16, time: TimeDelta) -> Uuid {
        let job = Uuid::now_v7();
        let parameters = self.parameters(json!({"ports":[]}));
        insert_job(
            work,
            job,
            ("application_admission", "claimed"),
            (parameters, 8, &[]),
        )
        .await;
        self.check(work, job, (sequence, time)).await;
        job
    }

    pub(super) async fn supersede(&self, work: &Work) {
        self.check(work, Uuid::now_v7(), (2, TimeDelta::seconds(15)))
            .await;
    }

    /// A probe of this request in `state` whose parameters are the exact ones, with each member
    /// of `substitute` written over them; its check row ends after `life`.
    pub(super) async fn probe_in(
        &self,
        work: &Work,
        (state, substitute): (&str, Value),
        life: TimeDelta,
    ) -> (Uuid, Value) {
        let job = Uuid::now_v7();
        let mut parameters = self.parameters(json!({"ports":[]}));
        for (member, value) in substitute.as_object().into_iter().flatten() {
            parameters[member] = value.clone();
        }
        insert_job(
            work,
            job,
            ("application_admission", state),
            (parameters.clone(), 8, &[]),
        )
        .await;
        self.check(work, job, (1, life)).await;
        (job, parameters)
    }

    fn parameters(&self, mut fields: Value) -> Value {
        fields["version"] = json!(1);
        fields["requestId"] = json!(self.id);
        fields["requestRevision"] = json!(1);
        fields["planDigest"] = json!(self.digest);
        fields["application"] = json!(self.application);
        fields
    }

    async fn check(&self, work: &Work, job: Uuid, (sequence, life): (i16, TimeDelta)) {
        sqlx::query(
            "INSERT INTO hosting.catalogue_override_checks
                  (request_id, job_id, device_id, enqueued_at, enqueued_until, sequence)
             VALUES ($1,$2,$3::uuid,$4,$5,$6)",
        )
        .bind(self.id)
        .bind(job)
        .bind(DOCKER_HOST)
        .bind(work.now())
        .bind(work.now() + life)
        .bind(sequence)
        .execute(&work.pool)
        .await
        .unwrap();
    }
}

pub(super) async fn apply(work: &Work) -> Uuid {
    let job = Uuid::now_v7();
    insert_job(
        work,
        job,
        ("catalogue_override_apply", "preparing"),
        (json!({}), 1800, &["compose_file"]),
    )
    .await;
    let context = format!("jobs.application_files:{job}:{DOCKER_HOST}:compose_file");
    let sealed = test_vault()
        .seal(&Secret::from(COMPOSE.to_owned()), context.as_bytes())
        .unwrap();
    sqlx::query("INSERT INTO jobs.application_files (job_id, purpose, sealed) VALUES ($1,'compose_file',$2)")
        .bind(job)
        .bind(sealed.to_bytes())
        .execute(&work.pool)
        .await
        .unwrap();
    job
}

async fn insert_job(
    work: &Work,
    job: Uuid,
    (kind, state): (&str, &str),
    (parameters, seconds, secrets): (Value, i64, &[&str]),
) {
    sqlx::query(
        "INSERT INTO jobs.jobs (id, work_type, kind, os, parameters, secrets, limit_seconds,
               limit_idle_seconds, limit_memory_bytes, limit_disk_bytes, limit_orphan_seconds,
               state, created_at, state_changed_at, machine_id, device_id, last_device_id,
               attempt, claimed_at, lease_ends_at)
         VALUES ($1,$2,'host','linux',$3,$4,$5,1,1,1,1,$6,$7,$7,$8::uuid,
                 CASE WHEN $6 IN ('claimed','preparing','finishing') THEN $8::uuid END,
                 CASE WHEN $6 IN ('claimed','preparing','finishing') THEN $8::uuid END,
                 CASE WHEN $6 IN ('claimed','preparing','finishing') THEN 1 ELSE 0 END,
                 CASE WHEN $6 IN ('claimed','preparing','finishing') THEN $7 END,
                 CASE WHEN $6 IN ('claimed','preparing','finishing') THEN $7 + interval '12 seconds' END)",
    )
    .bind(job)
    .bind(kind)
    .bind(parameters)
    .bind(secrets)
    .bind(seconds)
    .bind(state)
    .bind(work.now())
    .bind(DOCKER_HOST)
    .execute(&work.pool)
    .await
    .unwrap();
}

pub(super) async fn daemon_expires(work: &Work, interval: TimeDelta) {
    sqlx::query("UPDATE metrics.daemons SET expires_at = $1 WHERE device_id = $2::uuid")
        .bind(work.now() + interval)
        .bind(DOCKER_HOST)
        .execute(&work.pool)
        .await
        .unwrap();
}
