//! A session on the hub with a named account (THR-342, task TH255): the run holds the sign-in of that
//! account, an account that needs a new sign-in never falls to the default, and a named computer uses
//! its own.

use serde_json::json;
use sqlx::PgPool;

use super::{SECRET_PROMPT, START, Scene, code, input, started};
use crate::bots::{DEVICE, add_account};

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn thr_342_a_session_runs_with_the_account_that_it_names(pool: PgPool) {
    let mut scene = Scene::new(&pool).await;
    let work = add_account(&pool, "Work", b"{\"tokens\":\"work\"}").await;
    let mut named = input(SECRET_PROMPT);
    named["input"]["account"] = json!(work);
    let first = scene.bots.post(START, named).await;
    assert!(first["errors"].is_null(), "{first}");
    let start = started(&mut scene).await;
    assert_eq!(start.sign_in.account.to_string(), work);
    assert_eq!(start.sign_in.bytes.expose(), b"{\"tokens\":\"work\"}");

    let other_account = scene.bots.post(START, input(SECRET_PROMPT)).await;
    assert_eq!(
        other_account["errors"][0]["extensions"]["code"], "LAUNCH_CONFLICT",
        "the account is part of the start: {other_account}"
    );
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn thr_342_a_session_never_falls_to_the_default_account(pool: PgPool) {
    let scene = Scene::new(&pool).await;
    let work = add_account(&pool, "Work", b"{\"tokens\":\"work\"}").await;
    let mut named = input(SECRET_PROMPT);
    named["input"]["account"] = json!(work);
    let mut on_computer = named.clone();
    on_computer["input"]["device"] = json!(DEVICE);
    on_computer["input"]["folder"] = json!("/srv/app");
    let refused = scene.bots.post(START, on_computer).await;
    assert_eq!(code(&refused), "VALIDATION", "{refused}");

    sqlx::query("DELETE FROM bots.agent_account_values WHERE account_id = $1::uuid")
        .bind(&work)
        .execute(&pool)
        .await
        .unwrap();
    let unsigned = scene.bots.post(START, named.clone()).await;
    assert_eq!(code(&unsigned), "UNAVAILABLE", "{unsigned}");
    named["input"]["account"] = json!("0190a000-0000-7000-8000-00000000acc9");
    let unknown = scene.bots.post(START, named).await;
    assert_eq!(code(&unknown), "VALIDATION", "{unknown}");
}
