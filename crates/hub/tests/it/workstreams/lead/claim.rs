//! The member `tools` of a claimed item (K10 Section 6.5 E).

use axum::http::StatusCode;
use serde_json::json;
use sqlx::PgPool;

use super::{Desk, PVE_01, input};

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../fixtures", scripts("devices"))
)]
async fn wks_013_only_the_item_of_a_run_that_leads_names_its_tools(pool: PgPool) {
    let desk = Desk::new(&pool).await;
    let bot = desk.bot("plain").await;
    let plain = desk.launch().await;
    desk.opened(plain, &bot).await;
    let (status, item) = desk.claim().await;
    assert_eq!(status, StatusCode::OK, "{item}");
    assert_eq!(item["type"], "agent_thread");
    let parameters = item["parameters"].as_object().unwrap();
    assert_eq!(parameters["launch"], json!(plain), "{item}");
    assert!(!parameters.contains_key("tools"), "a run of a bot: {item}");
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../fixtures", scripts("devices"))
)]
async fn wks_013_the_item_of_a_lead_has_the_tools_of_its_workstream(pool: PgPool) {
    let desk = Desk::new(&pool).await;
    let workstream = desk.streams.made(input("Billing")).await["id"].clone();
    let run = desk.launch().await;
    desk.recorded(run, &workstream).await;
    let (status, item) = desk.claim().await;
    assert_eq!(status, StatusCode::OK, "{item}");
    assert_eq!(item["parameters"]["tools"], "workstream", "{item}");
    let sent = item.to_string();
    assert!(!sent.contains(workstream.as_str().unwrap()), "{sent}");
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../fixtures", scripts("devices"))
)]
async fn wks_049_the_offer_of_a_computer_says_whether_it_gives_the_tools(pool: PgPool) {
    let desk = Desk::new(&pool).await;
    let gives =
        || anima_hub::fleet::agent_threads::gives_lead_tools(&pool, PVE_01.parse().unwrap());
    assert!(!gives().await.unwrap(), "an Anima.ing that does not say it");
    let mut offer = Desk::offer();
    offer["leadTools"] = json!(true);
    desk.post("/work/v1/claim", offer).await;
    assert!(gives().await.unwrap());
    desk.claim().await;
    assert!(!gives().await.unwrap(), "the last offer counts");
}
