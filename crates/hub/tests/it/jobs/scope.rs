//! A daemon that is not on Anima OS sends the claims for containers, models and runners from
//! separate tasks (K10 Section 4, H62): one of them does not undo what a different one said.

use axum::http::StatusCode;
use daemon_core::wire::{ContainerAction, ContainerVerb};
use serde_json::{Value, json};
use sqlx::PgPool;

use super::{MAC_OFFICE_1, PVE_01, Work, build, claim_of, report_of};
use anima_hub::{
    fleet::events::{Actor, ClientAddr, Operator},
    work::jobs::{self, State},
};

fn hosting(device: &str, os: &str) -> Value {
    json!({
        "device": device, "switch": "on", "applications": "on",
        "types": ["container_action", "application_apply"], "kinds": ["host"],
        "os": os, "architecture": if os == "macos" { "aarch64" } else { "x86_64" },
        "free": { "slots": 0, "memoryBytes": 0, "diskBytes": 0 }, "holds": [], "unclean": false,
    })
}

pub(super) fn mac_hosting() -> Value {
    hosting(MAC_OFFICE_1, "macos")
}

pub(super) fn mac_model() -> Value {
    let mut claim = mac_hosting();
    claim["applications"] = json!("off");
    claim["types"] = json!(["model_pull"]);
    claim["kinds"] = json!(["model"]);
    claim
}

async fn claims(work: &Work, token: &str, claim: &Value) {
    let (status, text) = work.claim(token, claim).await;
    assert_eq!(status, StatusCode::NO_CONTENT, "{text}");
}

async fn targets(work: &Work) -> Value {
    let query = "{ applicationApplyTargets { id } }";
    let answer = work.daemons.operate(query, json!({})).await;
    answer["data"]["applicationApplyTargets"].clone()
}

async fn restart(work: &Work, device: &str) -> jobs::Job {
    let action = ContainerAction {
        container: "a".repeat(64),
        action: ContainerVerb::Restart,
    };
    let caller = Operator {
        actor: Actor::for_tests(),
        ..Operator::hub()
    };
    let asker = (caller, ClientAddr(super::PERMITTED.parse().unwrap()));
    let device = device.parse().unwrap();
    jobs::enqueue_container_action(work.queue(), (device, &action), asker, work.now())
        .await
        .unwrap()
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../fixtures", scripts("devices"))
)]
async fn h62_a_mac_hosts_and_its_model_claim_ends_nothing(pool: PgPool) {
    let work = Work::new(&pool).await;
    let token = work.daemons.token_for(MAC_OFFICE_1).await;
    claims(&work, &token, &mac_hosting()).await;
    let listed = json!([{ "id": MAC_OFFICE_1 }]);
    assert_eq!(targets(&work).await, listed);
    claims(&work, &token, &mac_model()).await;
    assert_eq!(targets(&work).await, listed);

    let queued = restart(&work, MAC_OFFICE_1).await;
    let (status, item) = work.claim(&token, &mac_hosting()).await;
    assert_eq!(
        (status, &item["id"]),
        (StatusCode::OK, &json!(queued.id.to_string()))
    );
    claims(&work, &token, &mac_model()).await;
    assert_eq!(work.job(queued.id).await.0.state, State::Claimed);

    let mut off = mac_hosting();
    (off["applications"], off["types"], off["kinds"]) = (json!("off"), json!([]), json!([]));
    claims(&work, &token, &off).await;
    assert_eq!(
        targets(&work).await,
        json!([]),
        "the hosting claim itself says that applications are off"
    );
    assert_eq!(work.job(queued.id).await.0.state, State::Failed);
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../fixtures", scripts("devices"))
)]
async fn h62_a_hosting_claim_and_a_runner_claim_keep_the_work_of_each_other(pool: PgPool) {
    let work = Work::new(&pool).await;
    let token = work.daemons.token_for(PVE_01).await;
    let job = work.enqueue(build()).await;
    let (status, item) = work.claim(&token, &claim_of(PVE_01, &json!([]))).await;
    assert_eq!(status, StatusCode::OK);

    claims(&work, &token, &hosting(PVE_01, "linux")).await;
    assert_eq!(work.job(job.id).await.0.state, State::Claimed);
    let (status, _) = work.report(&token, &report_of(&item, "preparing")).await;
    assert_eq!(status, StatusCode::OK);
    let said: (Vec<String>, Vec<String>, i64) =
        sqlx::query_as("SELECT types, kinds, free_slots FROM jobs.machines")
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(
        said,
        (
            ["container_action", "application_apply", "build", "runner"]
                .map(str::to_owned)
                .to_vec(),
            ["host", "container"].map(str::to_owned).to_vec(),
            1
        )
    );

    let queued = restart(&work, PVE_01).await;
    let (status, _) = work.claim(&token, &hosting(PVE_01, "linux")).await;
    assert_eq!(status, StatusCode::OK);
    let held = json!([{ "id": item["id"], "attempt": item["attempt"] }]);
    let mut runner = claim_of(PVE_01, &held);
    runner["types"] = json!(["runner"]);
    claims(&work, &token, &runner).await;
    assert_eq!(work.job(queued.id).await.0.state, State::Claimed);
    assert_eq!(targets(&work).await, json!([{ "id": PVE_01 }]));
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../fixtures", scripts("devices"))
)]
async fn h349_only_a_hosting_claim_renews_compose_availability(pool: PgPool) {
    let work = Work::new(&pool).await;
    let token = work.daemons.token_for(MAC_OFFICE_1).await;
    let available = json!([{"id": MAC_OFFICE_1}]);
    claims(&work, &token, &mac_hosting()).await;
    work.daemons.clock.advance(chrono::TimeDelta::seconds(20));
    claims(&work, &token, &mac_model()).await;
    assert_eq!(targets(&work).await, available);
    work.daemons.clock.advance(chrono::TimeDelta::seconds(11));
    claims(&work, &token, &mac_model()).await;
    assert_eq!(targets(&work).await, json!([]));
    claims(&work, &token, &mac_hosting()).await;
    assert_eq!(targets(&work).await, available);
}
