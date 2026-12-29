//! A5e, OD-W63. The unactivated K2 proposal is exercised only in this test
//! database. Existing readers see no private decision, even as database owner.
#[cfg(unix)]
mod restore;

use super::{PgPool, Uuid, json, kit};
use crate::projects::Kit;

async fn isolated(pool: &PgPool) {
    let mut tx = pool.begin().await.unwrap();
    for script in [
        include_str!("../../../../src/work/projects/store/private_builds.sql"),
        include_str!("../../../fixtures/private_builds.sql"),
    ] {
        sqlx::raw_sql(script).execute(&mut *tx).await.unwrap();
    }
    tx.commit().await.unwrap();
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn a5e_unknown_readers_replacements_and_retired_decisions_are_denied(pool: PgPool) {
    isolated(&pool).await;
    sqlx::raw_sql(include_str!("../../../fixtures/private_recovery.sql"))
        .execute(&pool)
        .await
        .unwrap();
    for statement in [
        "SELECT * FROM private_builds.consumed",
        "SELECT * FROM private_builds.summary(NULL,NULL)",
        "UPDATE private_builds.continuity SET held=false",
        "DELETE FROM private_builds.retired",
        "CREATE TABLE private_builds.unexpected (id int)",
    ] {
        let mut tx = pool.begin().await.unwrap();
        sqlx::query("SET LOCAL ROLE anima_runtime")
            .execute(&mut *tx)
            .await
            .unwrap();
        let denied = sqlx::query(statement).execute(&mut *tx).await.unwrap_err();
        assert_eq!(
            denied.as_database_error().unwrap().code().as_deref(),
            Some("42501"),
            "{statement}"
        );
        tx.rollback().await.unwrap();
    }
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn a5e_ordinary_job_readers_and_controls_cannot_address_private_results(pool: PgPool) {
    let kit = kit(&pool).await;
    crate::projects::set_projects(&pool, true).await;
    let manual = Uuid::from_u128(4);
    sqlx::query(
        "INSERT INTO jobs.jobs (id,work_type,kind,os,architecture,project_id,forge,owner,name,
            parameters,limit_seconds,limit_idle_seconds,limit_memory_bytes,limit_disk_bytes,
            limit_orphan_seconds,state,created_at,state_changed_at,attempt,ended_at)
         VALUES ($1,'build','container','linux','x86_64',$2,'github','me','source',
            $3,3900,300,2147483648,22548578304,90,'done',now(),now(),1,now())",
    )
    .bind(manual)
    .bind(Uuid::from_u128(16))
    .bind(
        json!({"recipe":"source_image_v1","commit":"ab".repeat(20),"target":"linux-x86_64",
        "strategy":"auto","trigger":"operator","origin":"other"}),
    )
    .execute(&pool)
    .await
    .unwrap();
    ordinary(&kit, manual).await;
    isolated(&pool).await;
    ordinary(&kit, manual).await;
    sqlx::raw_sql(
        "UPDATE private_builds.continuity SET held=false,older_readers_fenced=true;
        UPDATE private_builds.standing SET eligible=true;",
    )
    .execute(&pool)
    .await
    .unwrap();
    ordinary(&kit, manual).await;
    let jobs: Vec<Uuid> = sqlx::query_scalar("SELECT id FROM jobs.jobs")
        .fetch_all(&pool)
        .await
        .unwrap();
    assert_eq!(jobs, [manual]);
    let remaining: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM private_builds.results WHERE state='done' AND attempt=1",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(remaining, 1);
}

async fn ordinary(kit: &Kit, manual: Uuid) {
    let query = "query($project:ID!, $manual:ID!, $private:ID!){
        jobs(first:1,projectId:$project){nodes{id} pageInfo{hasNextPage}}
        public:sourceBuild(id:$manual){id}
        job(id:$private){job{id} log} sourceBuild(id:$private){id}
    }";
    // Neither a decision ID nor an exact recovery handle confers authority.
    for private in [Uuid::from_u128(6), Uuid::from_u128(7)] {
        let reply = kit
            .post(
                query,
                json!({"project":Uuid::from_u128(16),"manual":manual,"private":private}),
            )
            .await;
        assert_eq!(
            reply,
            json!({"data":{"jobs":{"nodes":[{"id":manual}],"pageInfo":{"hasNextPage":false}},
            "public":{"id":manual},"job":null,"sourceBuild":null}})
        );
        let stop = kit
            .post("mutation($id:ID!){stopJob(id:$id)}", json!({"id":private}))
            .await;
        assert_eq!(stop, json!({"data":{"stopJob":false}}));
    }
}
