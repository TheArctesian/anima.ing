//! The work route through the hub's routes (K10, `contracts/work-route.md`; task W3): a daemon
//! claims a job with its token, reports it, and the hub ends what a machine lost.

mod application_apply;
#[cfg(unix)]
mod artifacts;
mod catalogue_custody;
mod copies;
mod device_work;
mod flow;
mod follow;
mod found;
mod hosting;
mod keep_awake;
mod model;
mod model_work;
mod placement;
mod refusals;
mod scope;
mod source;
mod surface;
mod validation;
mod work_shape;

use anima_hub::{
    clock::Clock as _,
    fleet::events::{Bus, ClientAddr, Operator},
    ids::JobId,
    work::jobs::{self, Job, NewJob, Queue, Target},
};
use axum::{
    body::Body,
    http::{Request, StatusCode, header},
};
use daemon_core::wire::{Limits, WorkArchitecture, WorkKind, WorkOs, WorkRepository, WorkType};
use serde_json::{Value, json};
use sqlx::PgPool;

use crate::daemon::harness::{DOCKER_HOST, Daemons, MAC_OFFICE_1, PERMITTED, PVE_01};

const TEST_PROJECT: &str = "0191c000-0000-7000-8000-000000000090";

/// A hub with the fixture devices, and what a test needs to put a job in the queue.
struct Work {
    daemons: Daemons,
    pool: PgPool,
    bus: Bus,
}

fn build() -> NewJob {
    NewJob {
        work_type: WorkType::Build,
        kind: WorkKind::Container,
        os: Some(WorkOs::Linux),
        architecture: Some(WorkArchitecture::X86_64),
        project: None,
        target: Target::Repository(WorkRepository {
            forge: "github".to_owned(),
            owner: "example".to_owned(),
            name: "app".to_owned(),
        }),
        parameters: json!({
            "recipe": "desktop_release", "commit": "0123456789abcdef0123456789abcdef01234567",
            "target": "linux-x86_64", "version": "0.3.0", "trigger": "operator", "origin": "default_branch"
        }),
        secrets: Vec::new(),
        limits: Limits {
            seconds: 600,
            idle_seconds: 60,
            memory_bytes: 1 << 30,
            disk_bytes: 1 << 30,
            orphan_seconds: 600,
        },
        machine: None,
    }
}

fn runner() -> NewJob {
    NewJob {
        work_type: WorkType::Runner,
        project: Some(TEST_PROJECT.parse().unwrap()),
        parameters: json!({ "runnerVersion": "2.330.0", "runnerSha256": "9f".repeat(32), "labels": ["self-hosted", "anima"] }),
        secrets: vec!["jit_config".to_owned()],
        ..build()
    }
}

impl Work {
    async fn new(pool: &PgPool) -> Self {
        sqlx::query(
            "INSERT INTO projects.projects (id, slug, name, created_at)
                    VALUES ($1::uuid, 'work-tests', 'Work tests', clock_timestamp())",
        )
        .bind(TEST_PROJECT)
        .execute(pool)
        .await
        .unwrap();
        sqlx::query(
            "INSERT INTO jobs.project_devices (project_id, device_id)
             SELECT $1::uuid, id FROM devices.devices WHERE id IN ($2::uuid, $3::uuid)",
        )
        .bind(TEST_PROJECT)
        .bind(PVE_01)
        .bind(DOCKER_HOST)
        .execute(pool)
        .await
        .unwrap();
        Self {
            daemons: Daemons::new(pool).await,
            pool: pool.clone(),
            bus: Bus::new(64),
        }
    }

    fn queue(&self) -> Queue<'_> {
        Queue {
            db: &self.pool,
            bus: &self.bus,
        }
    }

    async fn enqueue(&self, wanted: NewJob) -> Job {
        let asker = (Operator::hub(), ClientAddr(PERMITTED.parse().unwrap()));
        jobs::enqueue(self.queue(), wanted, asker, self.now())
            .await
            .unwrap()
    }

    fn now(&self) -> chrono::DateTime<chrono::Utc> {
        self.daemons.clock.now()
    }

    async fn job(&self, id: JobId) -> (Job, String) {
        jobs::job_with_log(self.queue(), id).await.unwrap().unwrap()
    }

    /// `POST /work/v1/<route>` with `token` as the bearer; the status and the JSON of the body.
    async fn post(&self, route: &str, token: Option<&str>, body: &Value) -> (StatusCode, Value) {
        let mut request = Request::post(format!("/work/v1/{route}"))
            .header(header::CONTENT_TYPE, "application/json");
        if let Some(token) = token {
            request = request.header(header::AUTHORIZATION, format!("Bearer {token}"));
        }
        let request = request.body(Body::from(body.to_string())).unwrap();
        let (status, text) = self.daemons.send(request, PERMITTED).await;
        (status, serde_json::from_str(&text).unwrap_or(Value::Null))
    }

    async fn claim(&self, token: &str, claim: &Value) -> (StatusCode, Value) {
        self.post("claim", Some(token), claim).await
    }

    async fn report(&self, token: &str, report: &Value) -> (StatusCode, Value) {
        self.post("report", Some(token), report).await
    }
}

/// The claim of a Linux machine with one free slot that holds `holds`.
fn claim_of(device: &str, holds: &Value) -> Value {
    json!({
        "device": device, "switch": "on", "types": ["build", "runner"], "kinds": ["container"],
        "os": "linux", "architecture": "x86_64",
        "free": { "slots": 1, "memoryBytes": 8_589_934_592_u64, "diskBytes": 68_719_476_736_u64 },
        "holds": holds, "unclean": false, "buildRecipes": ["desktop_release"]
    })
}

fn report_of(job: &Value, state: &str) -> Value {
    let done = matches!(state, "done" | "failed" | "stopped" | "refused");
    let result = done.then(|| {
        json!({ "outcome": if state == "done" { "succeeded" } else { state }, "cause": null, "seconds": 7,
            "cleanup": { "isolation": "deleted", "checkout": "deleted", "secrets": "deleted", "keychain": "none" } })
    });
    json!({ "id": job["id"], "attempt": job["attempt"], "state": state, "result": result })
}
