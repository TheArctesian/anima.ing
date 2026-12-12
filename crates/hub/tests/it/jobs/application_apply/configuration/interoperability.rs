//! The signed configuration and operator follow extensions can be offered independently.

use super::*;

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../../fixtures", scripts("devices"))
)]
async fn h89_signed_configuration_report_with_null_follow_member_does_not_settle(pool: PgPool) {
    let work = Work::new(&pool).await;
    let daemon = work.daemons.token_for(PVE_01).await;
    enqueue(&work, PVE_01, (true, Actor::for_tests()))
        .await
        .unwrap();
    let item = begin(&work, &daemon, "application_apply", true).await;
    let terminal = result(&item, Some(("always", Value::Null)));
    let mut mixed = terminal.clone();
    mixed["containerFollowV1"] = Value::Null;
    let (_, refused) = work.report(&daemon, &mixed).await;
    assert_eq!(refused["error"], "MALFORMED");
    selected(&work, None, "RECONCILING").await;
    let accepted = work.report(&daemon, &terminal).await;
    assert_eq!(accepted.0, StatusCode::OK, "{accepted:?}");
    let recorded = selected(&work, None, "RECORDED").await;
    assert_eq!(
        recorded["recorded"]["services"][0]["restartPolicy"]["mode"],
        "ALWAYS"
    );
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../../fixtures", scripts("devices"))
)]
async fn h89_h92_combined_claim_negotiates_each_extension_for_its_own_work(pool: PgPool) {
    let mut work = Work::new(&pool).await;
    work.daemons = crate::daemon::harness::Daemons::served(&pool, work.now()).await;
    let daemon = work.daemons.token_for(PVE_01).await;
    enqueue(&work, PVE_01, (true, Actor::for_tests()))
        .await
        .unwrap();
    let started = work.daemons.operate(
        "mutation($device:ID!,$container:ID!,$request:ID!) {
            startContainerFollow(deviceId:$device,containerId:$container,requestId:$request,tail:0) {
                followId
            }
        }",
        json!({"device": PVE_01, "container":"a".repeat(64), "request":uuid::Uuid::new_v4()}),
    ).await;
    let follow = &started["data"]["startContainerFollow"]["followId"];
    assert!(follow.is_string(), "{started}");

    let mut offer = hosting(PVE_01, &json!([]));
    offer["types"] = json!(["application_apply", "container_follow"]);
    offer["applicationConfigurationV1"] = json!(true);
    offer["containerFollowV1"] = json!(true);
    let (first, application) = work.claim(&daemon, &offer).await;
    assert_eq!(first, StatusCode::OK, "{application}");
    assert_eq!(application["type"], "application_apply");
    assert_eq!(application["applicationConfigurationV1"], true);
    offer["holds"] = json!([{"id":application["id"], "attempt":application["attempt"]}]);
    let (next, timing) = work.claim(&daemon, &offer).await;
    assert_eq!(next, StatusCode::OK, "{timing}");
    assert_eq!(timing["type"], "container_follow");
    assert_eq!(&timing["id"], follow);
    assert!(timing.get("applicationConfigurationV1").is_none());
}
