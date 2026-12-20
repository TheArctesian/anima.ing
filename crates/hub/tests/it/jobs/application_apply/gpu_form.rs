//! H281 (R-916; K10 Section 4, version 0.12): the plan names the Compose file that the install
//! of a catalogue entry queues, from the newest claim of the machine with `applications` `on` and
//! its hardware.

use axum::http::StatusCode;
use chrono::TimeDelta;
use serde_json::{Value, json};
use sqlx::PgPool;

use super::{Work, fetch_for, hosting, preparing};
use crate::{
    daemon::harness::{Daemons, PVE_01},
    jobs::model::model_claim_for,
};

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

/// Installs kokoro on `PVE_01`, lets the hosting claim `on` take the apply, and gives the Compose
/// file that the hub releases to the machine.
async fn installed(work: &Work, daemon: &str, on: &Value) -> Value {
    let query = "mutation($device: ID!) { installCatalogueEntry(entryId: \"kokoro\", \
        deviceId: $device) { refusal apply { id } } }";
    let reply = work.daemons.operate(query, json!({"device": PVE_01})).await;
    let install = &reply["data"]["installCatalogueEntry"];
    assert!(install["refusal"].is_null(), "{reply}");
    let (_, item) = work.claim(daemon, on).await;
    assert_eq!(item["id"], install["apply"]["id"]);
    preparing(work, daemon, &item).await;
    let (status, body) = work
        .post("secret", Some(daemon), &fetch_for(&item, "compose_file"))
        .await;
    assert_eq!(status, StatusCode::OK);
    body["value"].clone()
}

/// The shipped GPU form of kokoro for `backend`.
fn shipped_form(backend: &str) -> String {
    catalogue::shipped()
        .into_iter()
        .find(|recipe| recipe.folder == "kokoro")
        .and_then(|recipe| {
            recipe
                .gpu_forms
                .into_iter()
                .find(|gpu| gpu.backend.name() == backend)
        })
        .expect("a shipped GPU form of kokoro")
        .compose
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
    let queued = installed(&work, &daemon, &on).await;
    assert_eq!(
        queued,
        shipped_form("rocm"),
        "the install queued another file"
    );
}

/// The model claim and the runner claim of the same daemon have `applications` `off` and no
/// member; between the plan and the install they change nothing (K10 Section 4, version 0.12).
#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../fixtures", scripts("devices"))
)]
async fn h281_a_model_claim_of_the_same_machine_keeps_the_gpu_form_of_the_plan(pool: PgPool) {
    let work = served(&pool).await;
    let daemon = work.daemons.token_for(PVE_01).await;
    hardware(&work, &["cuda"], &[None]).await;
    let on = claimed("on", Some("on"));
    assert_eq!(work.claim(&daemon, &on).await.0, StatusCode::NO_CONTENT);
    assert_eq!(form(&work).await["code"], "CUDA");

    let model = model_claim_for(PVE_01, &json!([]));
    assert!(model.get("applications").is_none() && model.get("graphicsProcessors").is_none());
    assert_eq!(work.claim(&daemon, &model).await.0, StatusCode::NO_CONTENT);
    let planned = form(&work).await;
    assert_eq!(
        planned["code"], "CUDA",
        "the model claim changed the reading"
    );
    assert_eq!(planned["file"], "compose.cuda.yaml");
    let queued = installed(&work, &daemon, &on).await;
    assert_eq!(
        queued,
        shipped_form("cuda"),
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
        (claimed("off", Some("on")), "NO_RECENT_CLAIM"),
        (claimed("on", Some("off")), "SETTING_OFF"),
        (claimed("on", None), "SETTING_NOT_SAID"),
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

/// Only a claim that the hub committed sets the reading (K10 Section 4, version 0.12): here the
/// store refuses the record of the machine when the transaction commits, after each other step of
/// the claim.
#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../fixtures", scripts("devices"))
)]
async fn h281_a_claim_that_rolls_back_changes_nothing(pool: PgPool) {
    let work = served(&pool).await;
    let daemon = work.daemons.token_for(PVE_01).await;
    hardware(&work, &["cuda"], &[None]).await;
    sqlx::raw_sql(
        "CREATE FUNCTION h281_refuse() RETURNS trigger LANGUAGE plpgsql AS \
            $$ BEGIN RAISE EXCEPTION 'the test refuses the machine'; END $$;
         CREATE CONSTRAINT TRIGGER h281_refuse AFTER INSERT OR UPDATE ON jobs.machines \
            DEFERRABLE INITIALLY DEFERRED FOR EACH ROW EXECUTE FUNCTION h281_refuse();",
    )
    .execute(&pool)
    .await
    .unwrap();
    let on = claimed("on", Some("on"));
    let (status, _) = work.claim(&daemon, &on).await;
    assert!(status.is_server_error(), "{status}");
    assert_eq!(
        form(&work).await["code"],
        "NO_RECENT_CLAIM",
        "a rolled-back claim counted"
    );

    sqlx::raw_sql("DROP TRIGGER h281_refuse ON jobs.machines")
        .execute(&pool)
        .await
        .unwrap();
    assert_eq!(work.claim(&daemon, &on).await.0, StatusCode::NO_CONTENT);
    assert_eq!(form(&work).await["code"], "CUDA");
}

const PLATFORM: &str = "query($device: ID!) { catalogueEntry(id: \"kokoro\") { \
    platformFit(deviceId: $device) { code platform file services reason } } }";

/// HOST-064 (task H315): the processor of `PVE_01` in its tool inventory (CAP-026).
async fn processor(work: &Work, architecture: &str) {
    sqlx::query(
        "INSERT INTO metrics.inventories (device_id, architecture, os, os_version, found_at)
         VALUES ($1::uuid, $2, 'linux', '24.04', $3)",
    )
    .bind(PVE_01)
    .bind(architecture)
    .bind(work.now())
    .execute(&work.pool)
    .await
    .unwrap();
}

/// The images of the `ROCm` form of kokoro have a build for `linux/amd64` only (task H314).
#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../fixtures", scripts("devices"))
)]
async fn h315_an_arm64_machine_is_refused_a_gpu_form_with_only_amd64_images(pool: PgPool) {
    let work = served(&pool).await;
    let daemon = work.daemons.token_for(PVE_01).await;
    let fit = async || {
        let reply = work
            .daemons
            .operate(PLATFORM, json!({"device": PVE_01}))
            .await;
        reply["data"]["catalogueEntry"]["platformFit"].clone()
    };
    assert_eq!(fit().await["code"], "UNKNOWN", "no inventory, no refusal");
    processor(&work, "aarch64").await;
    assert_eq!(
        fit().await,
        json!({"code": "FITS", "platform": "linux/arm64", "file": "compose.yaml",
            "services": [], "reason": "Each image has a build for this processor."})
    );
    hardware(&work, &["rocm"], &[None]).await;
    let on = claimed("on", Some("on"));
    assert_eq!(work.claim(&daemon, &on).await.0, StatusCode::NO_CONTENT);
    let rocm = fit().await;
    assert_eq!(
        (&rocm["code"], &rocm["file"], &rocm["services"]),
        (
            &json!("NOT_FOR_THIS_PROCESSOR"),
            &json!("compose.rocm.yaml"),
            &json!(["kokoro-tts"])
        )
    );
    let query = "mutation($device: ID!) { installCatalogueEntry(entryId: \"kokoro\", \
        deviceId: $device) { refusal reason apply { id } } }";
    let reply = work.daemons.operate(query, json!({"device": PVE_01})).await;
    let install = &reply["data"]["installCatalogueEntry"];
    assert_eq!(install["refusal"], "NOT_FOR_THIS_PROCESSOR", "{reply}");
    assert!(install["apply"].is_null());
    let (status, _) = work.claim(&daemon, &on).await;
    assert_eq!(status, StatusCode::NO_CONTENT, "the hub queued no apply");
}
