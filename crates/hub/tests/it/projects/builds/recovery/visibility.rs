//! A5c, PRO-010, PRO-021. Exercise real readers over a disposable visibility
//! boundary. The proposed class and summary exist only inside `SQLx` test databases.
use super::{Kit, PgPool, Uuid, Value, json, kit};

const PAGE: &str = "query($project:ID,$after:String) {
    jobs(first:1,after:$after,projectId:$project,state:DONE) {
        nodes{id} pageInfo{hasNextPage endCursor}
    }
}";
const DETAIL: &str = "query($id:ID!){job(id:$id){job{id} log} sourceBuild(id:$id){id}}";
const STOP: &str = "mutation($id:ID!){stopJob(id:$id)}";

async fn fixture(pool: &PgPool) {
    crate::projects::set_projects(pool, true).await;
    sqlx::raw_sql(include_str!("../../../../fixtures/build_visibility.sql"))
        .execute(pool)
        .await
        .unwrap();
}

fn id(n: u128) -> Uuid {
    Uuid::from_u128(n)
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn a5c_private_jobs_are_absent_before_lookahead_and_control(pool: PgPool) {
    let kit = kit(&pool).await;
    fixture(&pool).await;
    for project in [None, Some(id(16))] {
        let mut after = Value::Null;
        for n in [4, 2] {
            let reply = kit
                .post(PAGE, json!({"project":project,"after":after}))
                .await;
            let page = &reply["data"]["jobs"];
            assert_eq!(page["nodes"], json!([{"id":id(n)}]), "{reply}");
            let info = &page["pageInfo"];
            assert_eq!(info["hasNextPage"], n == 4);
            let cursor = &info["endCursor"];
            assert!(cursor.is_string() && cursor != &after);
            after = cursor.clone();
        }
        let reply = kit
            .post(PAGE, json!({"project":project,"after":after}))
            .await;
        assert_eq!(reply["data"]["jobs"]["nodes"], json!([]));
    }
    assert_hidden(&kit).await;
    let found = kit.post(DETAIL, json!({"id":id(4)})).await;
    assert_eq!(
        found,
        json!({"data":{"job":{"job":{"id":id(4)},"log":"manual log"},
        "sourceBuild":{"id":id(4)}}})
    );

    // Simulated pending state only. No submission, worker or claim.
    sqlx::query("UPDATE visibility.jobs SET state='queued',ended_at=NULL,attempt=0")
        .execute(&pool)
        .await
        .unwrap();
    for n in [1, 3, 5, 6, 99, 4] {
        let reply = kit.post(STOP, json!({"id":id(n)})).await;
        assert_eq!(reply, json!({"data":{"stopJob":n==4}}));
    }
    let changed: Vec<Uuid> = sqlx::query_scalar(
        "SELECT id FROM visibility.jobs WHERE state<>'queued' OR stop_reason IS NOT NULL",
    )
    .fetch_all(&pool)
    .await
    .unwrap();
    assert_eq!(changed, [id(4)]);
}

async fn assert_hidden(kit: &Kit) {
    for n in [1, 3, 5, 6, 99] {
        let reply = kit.post(DETAIL, json!({"id":id(n)})).await;
        assert_eq!(reply, json!({"data":{"job":null,"sourceBuild":null}}));
    }
}

async fn summary(pool: &PgPool, who: i32, handle: i32, tick: i32) -> Option<Value> {
    sqlx::query_scalar("SELECT visibility.summary($1,$2,$3)")
        .bind(who)
        .bind(handle)
        .bind(tick)
        .fetch_one(pool)
        .await
        .unwrap()
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn a5c_summary_is_scoped_and_retirement_never_exposes_the_job(pool: PgPool) {
    let kit = kit(&pool).await;
    fixture(&pool).await;
    let expected = Some(json!({"state":"done","attempt":1}));
    for principal in [1, 3] {
        assert_eq!(summary(&pool, principal, 71, -1).await, None);
        assert_eq!(summary(&pool, principal, 71, 29).await, None);
        assert_eq!(summary(&pool, principal, 71, 30).await, expected);
        assert_eq!(summary(&pool, principal, 71, 59).await, expected);
        assert_eq!(summary(&pool, principal, 72, 59).await, None);
        assert_eq!(summary(&pool, principal, 71, 60).await, None);
    }
    for stranger in [2, 4, 99] {
        assert_eq!(summary(&pool, stranger, 71, 59).await, None);
    }
    for change in [
        "UPDATE visibility.principal SET opted_in=false WHERE id=3",
        "UPDATE visibility.principal SET generation=2 WHERE id=3",
        "UPDATE visibility.principal SET active=false WHERE id=3",
        "UPDATE visibility.principal SET owner_id=2 WHERE id=3",
    ] {
        altered(&pool, change, expected.as_ref()).await;
    }
    for change in [
        "UPDATE visibility.principal SET generation=2 WHERE id=1",
        "UPDATE visibility.principal SET active=false WHERE id=1",
        "UPDATE visibility.receipt SET attempt=2",
        "UPDATE visibility.receipt SET project=gen_random_uuid()",
        "UPDATE visibility.receipt SET current_review=false",
        "UPDATE visibility.receipt SET job='00000000-0000-0000-0000-000000000004'",
        "UPDATE visibility.receipt SET job='00000000-0000-0000-0000-000000000003'",
        "UPDATE visibility.jobs SET audience=NULL",
    ] {
        altered(&pool, change, None).await;
    }
    // Even a contradictory ordinary flag cannot override a durable decision.
    sqlx::query("UPDATE visibility.jobs SET audience='ordinary' WHERE decision=71")
        .execute(&pool)
        .await
        .unwrap();
    assert_hidden(&kit).await;
    sqlx::query("DELETE FROM visibility.receipt")
        .execute(&pool)
        .await
        .unwrap();
    for principal in [1, 3] {
        assert_eq!(summary(&pool, principal, 71, 59).await, None);
    }
    assert_hidden(&kit).await;
}

async fn altered(pool: &PgPool, change: &str, owner: Option<&Value>) {
    let mut tx = pool.begin().await.unwrap();
    let changed = sqlx::query(change).execute(&mut *tx).await.unwrap();
    assert!(changed.rows_affected() > 0);
    let result: (Option<Value>, Option<Value>) =
        sqlx::query_as("SELECT visibility.summary(1,71,59),visibility.summary(3,71,59)")
            .fetch_one(&mut *tx)
            .await
            .unwrap();
    assert_eq!(result.0.as_ref(), owner, "{change}");
    assert_eq!(result.1, None, "{change}");
    tx.rollback().await.unwrap();
}
