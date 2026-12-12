//! Task H16 (R-823): the queue of an adopted project and the adopted list of a claim.
use axum::http::StatusCode;
use serde_json::{Value, json};
use sqlx::PgPool;

use super::super::{PVE_01, Work};
use super::{graphql::api_key, held, report_of};

const QUEUE: &str = "mutation($input: AdoptedApplyInput!) { queueAdoptedApply(input:$input) { id project action pull state reason } }";

fn input(project: &str, action: &str, pull: bool) -> Value {
    json!({"input":{"deviceId":PVE_01,"project":project,"action":action,"pull":pull}})
}

fn claim(adopted: Option<Value>, applications: &str) -> Value {
    let mut claim = json!({
        "device": PVE_01, "switch":"off", "applications": applications,
        "types":["adopted_apply"], "kinds":["host"], "os":"linux", "architecture":"x86_64",
        "free":{"slots":0,"memoryBytes":0,"diskBytes":0}, "holds": [], "unclean":true,
    });
    if let Some(list) = adopted {
        claim["adopted"] = list;
    }
    claim
}

fn list(name: &str) -> Value {
    json!({"complete":true,"projects":[{"name":name,"folder":"/srv/tracks",
        "files":["/srv/tracks/compose.yaml"]}]})
}

async fn stored(pool: &PgPool) -> Option<Value> {
    sqlx::query_scalar("select projects from jobs.adopted_lists")
        .fetch_optional(pool)
        .await
        .unwrap()
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../fixtures", scripts("devices"))
)]
async fn only_a_person_queues_an_adopted_project_and_readers_see_its_state(pool: PgPool) {
    let work = Work::new(&pool).await;
    let write = api_key(&work, "WRITE").await;
    let read = api_key(&work, "READ").await;
    let by_key = work
        .daemons
        .graphql(Some(&write), QUEUE, input("tracks", "UP", false))
        .await;
    assert_eq!(by_key["errors"][0]["extensions"]["code"], "FORBIDDEN");
    for refused in [
        input("tracks", "STOP", true),
        input("anima-tracks", "UP", false),
    ] {
        let answer = work.daemons.operate(QUEUE, refused).await;
        assert_eq!(
            answer["errors"][0]["extensions"]["code"], "VALIDATION",
            "{answer}"
        );
    }
    let rows: i64 = sqlx::query_scalar("select count(*) from jobs.jobs")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(rows, 0);

    let answer = work
        .daemons
        .operate(QUEUE, input("tracks", "UP", true))
        .await;
    let queued = &answer["data"]["queueAdoptedApply"];
    assert_eq!(
        (&queued["state"], &queued["action"], &queued["pull"]),
        (&json!("queued"), &json!("UP"), &json!(true)),
        "{answer}"
    );
    let status = work
        .daemons
        .graphql(
            Some(&read),
            "query($id:ID!){ adoptedApply(id:$id){ id project action pull state reason } }",
            json!({"id":queued["id"]}),
        )
        .await;
    assert_eq!(&status["data"]["adoptedApply"], queued);

    let token = work.daemons.token_for(PVE_01).await;
    let (status, item) = work.claim(&token, &claim(None, "on")).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(
        (&item["type"], &item["parameters"]),
        (
            &json!("adopted_apply"),
            &json!({"project":"tracks","action":"up","pull":true})
        )
    );
    let again = work
        .daemons
        .operate(QUEUE, input("tracks", "RESTART", false))
        .await;
    assert!(
        again["data"]["queueAdoptedApply"]["id"].is_string(),
        "{again}"
    );
    let holds = json!([held(&item)]);
    let mut holding = claim(None, "on");
    holding["holds"] = holds;
    assert_eq!(
        work.claim(&token, &holding).await.0,
        StatusCode::NO_CONTENT,
        "one item at a time for a project"
    );
    assert_eq!(
        work.report(&token, &report_of(&item, "preparing")).await.0,
        StatusCode::OK
    );
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../fixtures", scripts("devices"))
)]
async fn a_claim_keeps_a_sound_adopted_list_and_refuses_one_that_breaks_a_rule(pool: PgPool) {
    let work = Work::new(&pool).await;
    let token = work.daemons.token_for(PVE_01).await;
    let (status, _) = work.claim(&token, &claim(Some(list("tracks")), "on")).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    assert_eq!(
        stored(&pool).await,
        Some(list("tracks")["projects"].clone())
    );

    let (status, refusal) = work
        .claim(&token, &claim(Some(list("anima-tracks")), "on"))
        .await;
    assert_eq!(
        (status, &refusal["error"]),
        (StatusCode::BAD_REQUEST, &json!("MALFORMED"))
    );
    assert_eq!(
        stored(&pool).await,
        Some(list("tracks")["projects"].clone())
    );

    let (status, _) = work.claim(&token, &claim(None, "on")).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    assert!(
        stored(&pool).await.is_some(),
        "a claim with no list keeps it"
    );
    work.claim(&token, &claim(Some(list("tracks")), "off"))
        .await;
    assert_eq!(stored(&pool).await, None);
}
