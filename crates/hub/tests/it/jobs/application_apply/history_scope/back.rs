//! H128 keeps old readers and old jobs outside the opt-in summary.
mod verification;

use super::{
    APPLICATION, Actor, PVE_01, PgPool, StatusCode, Value, Work, bearer, code, enqueue, finish,
    hosting, json, key, summary,
};

const QUEUE: &str = "mutation($id:ID!) { queueApplicationBack(applicationId:$id) { id } }";
const HISTORY: &str = "query($app: ID!, $back: Boolean) {
    applicationWork(applicationId:$app, includeBack:$back) { nodes { id kind actorName } }
}";
const PAGE: &str = "query($app: ID!, $device: ID!, $after: String) {
    chosen: applicationHistorySummary(applicationId:$app, deviceId:$device, includeBack:true, first:1, after:$after) {
        nodes { id kind state reason queuedAt endedAt } pageInfo { endCursor hasNextPage }
    }
}";

async fn queue(work: &Work) -> Value {
    let result = work.daemons.operate(QUEUE, json!({"id":APPLICATION})).await;
    let id = result["data"]["queueApplicationBack"]["id"].clone();
    assert!(id.is_string(), "{result}");
    id
}

async fn installed(pool: &PgPool) -> (Work, String) {
    let work = Work::new(pool).await;
    let daemon = work.daemons.token_for(PVE_01).await;
    enqueue(&work, PVE_01, (true, Actor::for_tests()))
        .await
        .unwrap();
    finish(&work, &daemon, ("application_apply", "done")).await;
    (work, daemon)
}

async fn page(work: &Work, token: &str, after: &Value) -> Value {
    work.daemons
        .graphql(
            Some(token),
            PAGE,
            json!({"app":APPLICATION,"device":PVE_01,"after":after}),
        )
        .await
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../../fixtures", scripts("devices"))
)]
async fn h128_back_requires_opt_in_and_an_exact_live_grant(pool: PgPool) {
    let (work, daemon) = installed(&pool).await;
    let issued = key(&work, "h128", true).await;
    let token = bearer(&issued);
    let id = queue(&work).await;
    finish(&work, &daemon, ("application_back", "failed")).await;

    let args = json!({"app":APPLICATION,"back":true});
    let op = work.daemons.operate(HISTORY, args.clone()).await;
    let row = &op["data"]["applicationWork"]["nodes"][0];
    assert_eq!(row["id"], id, "{op}");
    assert_eq!(row["kind"], "BACK");
    assert_eq!(row["actorName"], crate::hub::USERNAME);
    assert_eq!(
        code(&work.daemons.graphql(Some(token), HISTORY, args).await),
        "FORBIDDEN"
    );
    for back in [json!(false), Value::Null] {
        let old = work
            .daemons
            .operate(HISTORY, json!({"app":APPLICATION,"back":back}))
            .await;
        assert_eq!(
            old["data"]["applicationWork"]["nodes"][0]["kind"], "INSTALL",
            "{old}"
        );
    }
    let old = summary(&work, token, (PVE_01, Value::Null)).await;
    assert_eq!(old["data"]["chosen"]["nodes"][0]["kind"], "INSTALL");
    assert_eq!(old["data"]["chosen"]["pageInfo"]["hasNextPage"], false);
    let result = page(&work, token, &Value::Null).await;
    let row = &result["data"]["chosen"]["nodes"][0];
    assert_eq!(row["kind"], "BACK", "{result}");
    assert_eq!(row["state"], "FAILED");
    assert_eq!(row["reason"], "limit_disk");
    assert!(row["id"].as_str().unwrap().starts_with("ah82_"));
    assert!(!result.to_string().contains(id.as_str().unwrap()));
    let after = &result["data"]["chosen"]["pageInfo"]["endCursor"];
    assert!(after.is_string());
    let more = page(&work, token, after).await;
    assert_eq!(
        more["data"]["chosen"]["nodes"][0],
        old["data"]["chosen"]["nodes"][0]
    );

    sqlx::query("UPDATE jobs.application_machines SET history_generation=gen_random_uuid()")
        .execute(&pool)
        .await
        .unwrap();
    assert_eq!(
        page(&work, token, after).await,
        json!({"data":{"chosen":null}})
    );
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../../fixtures", scripts("devices"))
)]
async fn h128_unstamped_legacy_back_is_only_in_operator_history(pool: PgPool) {
    let (work, daemon) = installed(&pool).await;
    let id = queue(&work).await;
    finish(&work, &daemon, ("application_back", "failed")).await;
    let deleted = sqlx::query("DELETE FROM jobs.application_history_work WHERE kind='back'")
        .execute(&pool)
        .await
        .unwrap();
    assert_eq!(deleted.rows_affected(), 1);
    let issued = key(&work, "h128-legacy", true).await;
    let result = page(&work, bearer(&issued), &Value::Null).await;
    assert_eq!(result["data"]["chosen"]["nodes"][0]["kind"], "INSTALL");
    let op = work
        .daemons
        .operate(HISTORY, json!({"app":APPLICATION,"back":true}))
        .await;
    assert_eq!(op["data"]["applicationWork"]["nodes"][0]["id"], id);
    queue(&work).await;
    sqlx::query("UPDATE jobs.application_machines SET history_generation=gen_random_uuid()")
        .execute(&pool)
        .await
        .unwrap();
    let mut offer = hosting(PVE_01, &json!([]));
    offer["types"] = json!(["application_back"]);
    assert_eq!(work.claim(&daemon, &offer).await.0, StatusCode::NO_CONTENT);
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../../fixtures", scripts("devices"))
)]
async fn h128_queued_back_needs_its_exact_stamp_even_on_a_legacy_binding(pool: PgPool) {
    let (work, daemon) = installed(&pool).await;
    queue(&work).await;
    let mut offer = hosting(PVE_01, &json!([]));
    offer["types"] = json!(["application_back"]);
    for change in [
        "UPDATE jobs.application_history_work SET device_id=gen_random_uuid() WHERE kind='back'",
        "DELETE FROM jobs.application_history_work WHERE kind='back'",
        "UPDATE jobs.application_machines SET history_legacy=true",
    ] {
        let changed = sqlx::query(change).execute(&pool).await.unwrap();
        assert_eq!(changed.rows_affected(), 1);
        assert_eq!(work.claim(&daemon, &offer).await.0, StatusCode::NO_CONTENT);
    }
}

async fn waiting(pool: &PgPool, owner: i32, query: &str) {
    use std::time::Duration;

    tokio::time::timeout(Duration::from_secs(8), async {
        loop {
            let waiting: bool = sqlx::query_scalar(
                "SELECT EXISTS (SELECT 1 FROM pg_stat_activity WHERE datname=current_database()
                    AND query LIKE $2 AND $1=ANY(pg_blocking_pids(pid)))",
            )
            .bind(owner)
            .bind(query)
            .fetch_one(pool)
            .await
            .unwrap();
            if waiting {
                return;
            }
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    })
    .await
    .expect("rollback must wait for the selected lock");
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../../fixtures", scripts("devices"))
)]
async fn h128_back_never_follows_a_reinstall_during_admission(pool: PgPool) {
    let (work, _) = installed(&pool).await;
    let mut replacement = pool.begin().await.unwrap();
    let owner: i32 = sqlx::query_scalar(
        "SELECT pg_backend_pid() FROM devices.devices WHERE id::text = $1 FOR UPDATE",
    )
    .bind(PVE_01)
    .fetch_one(&mut *replacement)
    .await
    .unwrap();
    let (result, ()) = tokio::join!(
        work.daemons.operate(QUEUE, json!({"id":APPLICATION})),
        async {
            waiting(&pool, owner, "%FROM devices.devices%FOR UPDATE%").await;
            sqlx::query("DELETE FROM jobs.application_machines WHERE application_id::text = $1")
                .bind(APPLICATION)
                .execute(&mut *replacement)
                .await
                .unwrap();
            sqlx::query(
                "INSERT INTO jobs.application_machines
                    (application_id, device_id, history_known, history_installed)
                 VALUES ($1::text::uuid, $2::text::uuid, true, true)",
            )
            .bind(APPLICATION)
            .bind(PVE_01)
            .execute(&mut *replacement)
            .await
            .unwrap();
            replacement.commit().await.unwrap();
        }
    );
    assert_eq!(code(&result), "CONFLICT", "{result}");
    let (ordinal, jobs): (i64, i64) = sqlx::query_as(
        "SELECT history_ordinal, (SELECT count(*) FROM jobs.jobs WHERE work_type='application_back')
         FROM jobs.application_machines WHERE application_id::text=$1",
    )
    .bind(APPLICATION)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!((ordinal, jobs), (0, 0));
    queue(&work).await;
}
