//! Model items of `jobs::enqueue` through the work route (K11 Sections 2, 3 and 7; compute plan
//! tasks L1-5 and L1-7). The rules of the hand-out are tested in `model_work.rs` (R-474).

use anima_hub::work::jobs::{self, NewJob, Target};
use axum::http::StatusCode;
use daemon_core::{
    model_work::names::Actor,
    wire::{MODEL_TYPES, WorkKind, WorkType},
};
use serde_json::{Value, json};

use super::{Work, build, claim_of};
use crate::daemon::harness::PVE_01;

fn model(work_type: WorkType, parameters: Value) -> NewJob {
    NewJob {
        work_type,
        kind: WorkKind::Model,
        os: None,
        architecture: None,
        target: Target::Model { actor: Actor::Hub },
        parameters,
        machine: Some(PVE_01.parse().unwrap()),
        ..build()
    }
}

/// The claim of a Linux machine that takes model items and holds `holds`.
pub(super) fn model_claim(holds: &Value) -> Value {
    model_claim_for(PVE_01, holds)
}

pub(super) fn model_claim_for(device: &str, holds: &Value) -> Value {
    let mut claim = claim_of(device, holds);
    claim["kinds"] = json!(["container", "model"]);
    let mut types = vec![json!("build"), json!("runner")];
    types.extend(MODEL_TYPES.iter().map(|each| json!(each)));
    claim["types"] = json!(types);
    claim
}

/// A machine with room for each model item of these tests: the hub gives ordinary model work only
/// within the shares of the device policy of the hardware that the machine reported (R-474).
pub(super) async fn hardware(work: &Work) {
    hardware_on(work, PVE_01).await;
}

pub(super) async fn hardware_on(work: &Work, device: &str) {
    sqlx::query(
        "INSERT INTO metrics.hardware (device_id, system_memory_bytes, free_disk_bytes, cpu_features,
            backend_names, backend_reasons, power_source, found_at)
         VALUES ($1::uuid, $2, $2, '{}', '{}', '{}', 'mains', $3)",
    )
    .bind(device)
    .bind(1_i64 << 40)
    .bind(work.now())
    .execute(&work.pool)
    .await
    .unwrap();
}

/// The first claim of the machine, so that the hub knows it and takes a model item for it.
async fn learned(work: &Work) -> String {
    let token = work.daemons.token_for(PVE_01).await;
    let (status, _) = work.claim(&token, &model_claim(&json!([]))).await;
    assert_eq!(status, StatusCode::NO_CONTENT, "the hub learns the machine");
    hardware(work).await;
    token
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../fixtures", scripts("devices"))
)]
async fn a_model_item_goes_before_a_job_and_takes_no_slot(pool: sqlx::PgPool) {
    let work = Work::new(&pool).await;
    let token = learned(&work).await;
    let job = work.enqueue(build()).await;
    let report = work.enqueue(model(WorkType::ModelReport, json!({}))).await;

    let (status, item) = work.claim(&token, &model_claim(&json!([]))).await;
    assert_eq!(status, StatusCode::OK, "{item}");
    assert_eq!(item["id"], json!(report.id.to_string()));

    let holds = json!([{ "id": item["id"], "attempt": item["attempt"] }]);
    let (status, item) = work.claim(&token, &model_claim(&holds)).await;
    assert_eq!(
        status,
        StatusCode::OK,
        "a held model item leaves the slot: {item}"
    );
    assert_eq!(item["id"], json!(job.id.to_string()));
    assert!(item.get("actor").is_none(), "a job has no actor: {item}");
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../fixtures", scripts("devices"))
)]
async fn pull_010_a_gated_pull_reaches_a_machine_with_no_project_list(pool: sqlx::PgPool) {
    let work = Work::new(&pool).await;
    let token = learned(&work).await;
    let gated = work
        .enqueue(NewJob {
            secrets: vec!["hf_token".to_owned()],
            ..model(WorkType::ModelPull, json!({ "gated": true }))
        })
        .await;

    let (status, item) = work.claim(&token, &model_claim(&json!([]))).await;
    assert_eq!(status, StatusCode::OK, "{item}");
    assert_eq!(item["id"], json!(gated.id.to_string()));
    assert_eq!(item["secrets"], json!(["hf_token"]));
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../fixtures", scripts("devices"))
)]
async fn a_model_item_is_refused_unless_it_is_whole(pool: sqlx::PgPool) {
    let work = Work::new(&pool).await;
    learned(&work).await;
    let asker = (
        anima_hub::fleet::events::Operator::hub(),
        anima_hub::fleet::events::ClientAddr(crate::daemon::harness::PERMITTED.parse().unwrap()),
    );
    let half = [
        NewJob {
            kind: WorkKind::Container,
            ..model(WorkType::ServerStart, json!({}))
        },
        NewJob {
            work_type: WorkType::Build,
            ..model(WorkType::ServerStart, json!({}))
        },
        NewJob {
            target: build().target,
            ..model(WorkType::ServerStart, json!({}))
        },
        NewJob {
            secrets: vec!["hf_token".to_owned()],
            ..model(WorkType::ServerStart, json!({}))
        },
        NewJob {
            secrets: vec!["hf_token".to_owned()],
            ..model(WorkType::ModelPull, json!({ "gated": false }))
        },
        NewJob {
            machine: None,
            ..model(WorkType::ServerStart, json!({}))
        },
    ];
    for wanted in half {
        let refused = jobs::enqueue(work.queue(), wanted.clone(), asker.clone(), work.now()).await;
        assert!(
            matches!(refused, Err(jobs::Error::Invalid(_))),
            "{wanted:?}: {refused:?}"
        );
    }
    let gated = NewJob {
        secrets: vec!["hf_token".to_owned()],
        ..model(WorkType::ModelPull, json!({ "gated": true }))
    };
    assert!(
        jobs::enqueue(work.queue(), gated, asker, work.now())
            .await
            .is_ok()
    );
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../fixtures", scripts("devices"))
)]
async fn a_model_item_is_taken_whatever_the_last_claim_of_its_machine_offered(pool: sqlx::PgPool) {
    let work = Work::new(&pool).await;
    let token = learned(&work).await;
    let mut builds_only = claim_of(PVE_01, &json!([]));
    builds_only["switch"] = json!("off");
    assert_eq!(
        work.claim(&token, &builds_only).await.0,
        StatusCode::NO_CONTENT
    );

    let report = work.enqueue(model(WorkType::ModelReport, json!({}))).await;
    let (status, item) = work.claim(&token, &model_claim(&json!([]))).await;
    assert_eq!(status, StatusCode::OK, "{item}");
    assert_eq!(item["id"], json!(report.id.to_string()));
}
