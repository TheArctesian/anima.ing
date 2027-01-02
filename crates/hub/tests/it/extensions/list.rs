//! `extensions` lists the registry (EXT-001).

use serde_json::Value;
use sqlx::PgPool;

use super::{LIST, signed_in};

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn ext_001_a_new_database_lists_sixteen_and_only_the_fixed_one_is_on(pool: PgPool) {
    let (hub, token) = signed_in(&pool).await;
    let response = hub.post(Some(&token), LIST, Value::Null).await;
    let listed = response["data"]["extensions"].as_array().unwrap();
    assert_eq!(listed.len(), 16, "{response}");
    let on: Vec<_> = listed
        .iter()
        .filter(|e| e["on"] == true)
        .map(|e| e["key"].as_str().unwrap())
        .collect();
    assert_eq!(on, ["integrations"]);
    let built: Vec<_> = listed
        .iter()
        .filter(|e| e["built"] == true)
        .map(|e| e["key"].as_str().unwrap())
        .collect();
    assert_eq!(
        built,
        ["projects", "code", "voice", "integrations", "library"],
        "update when an extension ships"
    );
    let projects = listed.iter().find(|e| e["key"] == "projects").unwrap();
    assert_eq!(projects["built"], true);
    assert_eq!(projects["navigation"]["route"], "/projects");
    assert_eq!(projects["dataClass"], "C");
    assert_eq!(projects["changedAt"], Value::Null);
    let gateway = listed.iter().find(|e| e["key"] == "model_gateway").unwrap();
    assert_eq!(gateway["needs"][0], "secrets");
    assert_eq!(gateway["built"], false);
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn ext_024_voice_control_is_built_and_off_and_has_no_page(pool: PgPool) {
    let (hub, token) = signed_in(&pool).await;
    let listed = hub.post(Some(&token), LIST, Value::Null).await;
    let all = listed["data"]["extensions"].as_array().unwrap();
    let voice = all.iter().find(|each| each["key"] == "voice").unwrap();
    assert_eq!(
        (&voice["on"], &voice["built"]),
        (&false.into(), &true.into())
    );
    assert!(voice["navigation"].is_null(), "{voice}");
}
