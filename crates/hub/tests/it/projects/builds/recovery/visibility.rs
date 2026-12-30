//! A5c, PRO-010, PRO-021. Exercise real readers over a disposable visibility
//! boundary. The proposed class exists only inside `SQLx` test databases.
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
