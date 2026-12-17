mod push;
mod visibility;

use super::{PgPool, QUEUE, Repo, Uuid, Value, json, kit, list};
use crate::projects::Kit;

const LOOKUP: &str =
    "query($input:SourceBuildInput!){sourceBuildRecovery(input:$input){id state attempt}}";

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn a2r_recovers_only_a_bound_source_without_a_second_job(pool: PgPool) {
    let kit = kit(&pool).await;
    let account = kit.connect().await;
    let mut repo = Repo::new(1, "me/source");
    repo.private = false;
    list(&kit.stub, &[repo]);
    kit.run(account).await;
    let project = kit.project("source").await;
    let input = json!({"input":{"repository":project["repositories"][0]["id"],
        "request":Uuid::now_v7(),"commit":"ab".repeat(20),"target":"LINUX_AARCH64"}});
    let key = "sourceBuildRecovery";
    let missing = json!({"data":{(key):null}});
    assert_eq!(kit.post(LOOKUP, input.clone()).await, missing);
    let queued = kit.post(QUEUE, input.clone()).await;
    let job = &queued["data"]["queueSourceBuild"];
    assert!(job["id"].is_string(), "{queued}");
    let (a, b) = tokio::join!(
        kit.post(LOOKUP, input.clone()),
        kit.post(LOOKUP, input.clone())
    );
    assert_eq!(a["data"][key], *job, "{a}");
    assert_eq!(a, b);
    for (field, value) in [
        ("request", json!(Uuid::now_v7())),
        ("request", Value::Null),
        ("target", json!("LINUX_X86_64")),
        ("memoryMib", json!(1024)),
        ("strategy", json!("RAILPACK")),
        ("commit", json!("cd".repeat(20))),
        ("repository", json!(Uuid::now_v7())),
    ] {
        let mut changed = input.clone();
        changed["input"][field] = value;
        assert_eq!(kit.post(LOOKUP, changed).await, missing, "{field}");
    }
    linked_access(&kit, &input).await;
    repository_access(&kit, &input).await;
    missing_evidence(&kit, &input).await;
    assert_eq!(
        sqlx::query_scalar::<_, i64>("select count(*) from jobs.jobs")
            .fetch_one(&pool)
            .await
            .unwrap(),
        1
    );
}

async fn repository_access(kit: &Kit, input: &Value) {
    crate::sources::set_projects(&kit.pool, false).await;
    assert!(kit.post(LOOKUP, input.clone()).await["errors"].is_array());
    crate::sources::set_projects(&kit.pool, true).await;
    for change in [
        "update projects.repositories set archived=true",
        "update projects.repositories set archived=false,external_id='912'",
    ] {
        sqlx::query(change).execute(&kit.pool).await.unwrap();
        let reply = kit.post(LOOKUP, input.clone()).await;
        assert_eq!(reply, json!({"data":{"sourceBuildRecovery":null}}));
    }
    sqlx::query("update projects.repositories set external_id='1'")
        .execute(&kit.pool)
        .await
        .unwrap();
    assert!(kit.post(LOOKUP, input.clone()).await["data"]["sourceBuildRecovery"]["id"].is_string());
}

async fn missing_evidence(kit: &Kit, input: &Value) {
    for change in [
        "update jobs.source_build_submissions set public_account=gen_random_uuid()",
        "update jobs.source_build_submissions set public_account=null,public_repository=null",
        "delete from jobs.source_build_submissions",
    ] {
        sqlx::query(change).execute(&kit.pool).await.unwrap();
        assert_eq!(
            kit.post(LOOKUP, input.clone()).await,
            json!({"data":{"sourceBuildRecovery":null}})
        );
    }
}

async fn linked_access(kit: &Kit, input: &Value) {
    let linked = kit
        .post(
            r#"mutation { issueCommandLineToken(computer: "Fixture") { token } }"#,
            json!({}),
        )
        .await;
    let token = linked["data"]["issueCommandLineToken"]["token"]
        .as_str()
        .unwrap();
    let found = kit.hub.post(Some(token), LOOKUP, input.clone()).await;
    assert!(
        found["data"]["sourceBuildRecovery"]["id"].is_string(),
        "{found}"
    );
    let change = "update access.api_tokens set expires_at=$1 where id in
        (select parent_id from access.api_tokens where kind='command_line')";
    sqlx::query(change)
        .bind(crate::hub::start())
        .execute(&kit.pool)
        .await
        .unwrap();
    let expired = kit.hub.post(Some(token), LOOKUP, input.clone()).await;
    assert!(expired["errors"].is_array(), "{expired}");
    sqlx::query(change)
        .bind(crate::hub::start() + chrono::TimeDelta::hours(1))
        .execute(&kit.pool)
        .await
        .unwrap();
    sqlx::query("delete from access.api_tokens where kind='command_line'")
        .execute(&kit.pool)
        .await
        .unwrap();
    let revoked = kit.hub.post(Some(token), LOOKUP, input.clone()).await;
    assert!(revoked["errors"].is_array(), "{revoked}");
}
