//! H281 (R-916; K10 Section 4, version 0.12): the plan names the Compose file that the install
//! of a catalogue entry queues, from the newest claim of the machine and its hardware.

use axum::http::StatusCode;
use chrono::TimeDelta;
use serde_json::{Value, json};
use sqlx::PgPool;

use super::{Work, fetch_for, hosting, preparing};
use crate::daemon::harness::{Daemons, PVE_01};

const FORM: &str = "query($device: ID!) { catalogueEntry(id: \"kokoro\") { \
    installForm(deviceId: $device) { file backend code reason } } }";

async fn form(work: &Work) -> Value {
    let reply = work.daemons.operate(FORM, json!({"device": PVE_01})).await;
    reply["data"]["catalogueEntry"]["installForm"].clone()
}

/// The hardware values of `PVE_01` (K8 `capabilities.hardware`): each backend is usable unless it
/// has a state.
async fn hardware(work: &Work, backends: &[&str], states: &[Option<&str>]) {
    sqlx::query(
        "INSERT INTO metrics.hardware (device_id, system_memory_bytes, free_disk_bytes, \
            cpu_features, backend_names, backend_reasons, found_at)
         VALUES ($1::uuid, 1000, 1000, '{}', $2, $3, $4)",
    )
    .bind(PVE_01)
    .bind(backends)
    .bind(states)
    .bind(work.now())
    .execute(&work.pool)
    .await
    .unwrap();
}

/// The whole hub as `main.rs` serves it: its claim route and `/graphql` share the newest claims.
async fn served(pool: &PgPool) -> Work {
    let mut work = Work::new(pool).await;
    work.daemons = Daemons::served(pool, work.now()).await;
    work
}

fn claimed(applications: &str, graphics: Option<&str>) -> Value {
    let mut claim = hosting(PVE_01, &json!([]));
    claim["applications"] = Value::from(applications);
    if let Some(graphics) = graphics {
        claim["graphicsProcessors"] = Value::from(graphics);
    }
    claim
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../fixtures", scripts("devices"))
)]
async fn h281_the_install_queues_the_gpu_form_that_the_plan_names(pool: PgPool) {
    let work = served(&pool).await;
    let daemon = work.daemons.token_for(PVE_01).await;
    hardware(&work, &["cuda", "rocm"], &[Some("no_driver"), None]).await;
    assert_eq!(form(&work).await["code"], "NO_RECENT_CLAIM");

    let on = claimed("on", Some("on"));
    assert_eq!(work.claim(&daemon, &on).await.0, StatusCode::NO_CONTENT);
    let planned = form(&work).await;
    assert_eq!(
        planned,
        json!({"file": "compose.rocm.yaml", "backend": "rocm", "code": "ROCM",
            "reason": "the GPU form for ROCm: the machine gives a graphics processor of AMD"})
    );

    let query = "mutation($device: ID!) { installCatalogueEntry(entryId: \"kokoro\", \
        deviceId: $device) { refusal apply { id } } }";
    let reply = work.daemons.operate(query, json!({"device": PVE_01})).await;
    let install = &reply["data"]["installCatalogueEntry"];
    assert!(install["refusal"].is_null(), "{reply}");
    let (_, item) = work.claim(&daemon, &on).await;
    assert_eq!(item["id"], install["apply"]["id"]);
    preparing(&work, &daemon, &item).await;
    let (status, body) = work
        .post("secret", Some(&daemon), &fetch_for(&item, "compose_file"))
        .await;
    assert_eq!(status, StatusCode::OK);
    let shipped = catalogue::shipped();
    let kokoro = shipped.iter().find(|recipe| recipe.folder == "kokoro");
    let rocm = kokoro
        .and_then(|recipe| {
            recipe
                .gpu_forms
                .iter()
                .find(|gpu| gpu.backend.name() == "rocm")
        })
        .expect("the shipped ROCm form of kokoro");
    assert_eq!(
        body["value"], rocm.compose,
        "the install queued another file"
    );
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../fixtures", scripts("devices"))
)]
async fn h281_only_a_fresh_claim_with_applications_and_the_setting_on_gives_a_gpu_form(
    pool: PgPool,
) {
    let work = served(&pool).await;
    let daemon = work.daemons.token_for(PVE_01).await;
    hardware(&work, &["cuda"], &[None]).await;
    for (claim, code) in [
        (claimed("on", Some("off")), "SETTING_OFF"),
        (claimed("on", None), "SETTING_NOT_SAID"),
        (claimed("off", Some("on")), "SETTING_NOT_SAID"),
        (claimed("on", Some("on")), "CUDA"),
    ] {
        work.claim(&daemon, &claim).await;
        let planned = form(&work).await;
        assert_eq!(planned["code"], code, "{claim}");
        let file = if code == "CUDA" {
            "compose.cuda.yaml"
        } else {
            "compose.yaml"
        };
        assert_eq!(planned["file"], file);
    }
    work.daemons.clock.advance(TimeDelta::seconds(31));
    let stale = form(&work).await;
    assert_eq!(stale["code"], "NO_RECENT_CLAIM");
    assert_eq!(stale["backend"], Value::Null);
}
