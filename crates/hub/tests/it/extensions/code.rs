//! Code is an extension that an update leaves on for a hub in use (EXT-021).

use serde_json::Value;
use sqlx::{PgPool, migrate::Migrator};

use super::{LIST, signed_in};
use crate::hub::{Hub, set_operator, start};

/// The migration that makes Code an extension.
const SWITCH: i64 = 2021;

async fn shown(hub: &Hub, token: &str) -> Value {
    let listed = hub.post(Some(token), LIST, Value::Null).await;
    (listed["data"]["extensions"].as_array())
        .and_then(|all| all.iter().find(|each| each["key"] == "code"))
        .unwrap_or_else(|| panic!("Code is not listed: {listed}"))
        .clone()
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn ext_021_a_new_hub_has_code_off(pool: PgPool) {
    let (hub, token) = signed_in(&pool).await;
    let code = shown(&hub, &token).await;
    assert_eq!((&code["on"], &code["built"]), (&false.into(), &true.into()));
    assert_eq!(code["navigation"]["route"], "/code");
    assert_eq!(code["dataClass"], "B");
}

#[sqlx::test(migrations = false)]
async fn ext_021_an_update_keeps_code_on_for_a_hub_in_use(pool: PgPool) {
    let all = &anima_hub::MIGRATIONS;
    let before = (all.iter().filter(|each| each.version != SWITCH).cloned()).collect::<Vec<_>>();
    assert_eq!(before.len() + 1, all.iter().count());
    let before = Migrator {
        migrations: before.into(),
        ..Migrator::DEFAULT
    };
    before.run(&pool).await.unwrap();
    set_operator(&pool).await;

    all.run(&pool).await.unwrap();

    let hub = Hub::new(&pool, start());
    let token = hub.token().await;
    assert_eq!(shown(&hub, &token).await["on"], true);
}
