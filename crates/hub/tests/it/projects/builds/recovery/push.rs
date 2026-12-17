//! A5a, PRO-010, PRO-021. A synthetic push job ID is never a manual receipt (R-882).
use super::{Kit, LOOKUP, PgPool, QUEUE, Repo, Uuid, Value, json, kit, list};

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn a5a_manual_recovery_requires_its_own_submission_and_operator_inputs(pool: PgPool) {
    let kit = kit(&pool).await;
    let account = kit.connect().await;
    let mut repo = Repo::new(1, "me/source");
    repo.private = false;
    list(&kit.stub, &[repo]);
    kit.run(account).await;
    let project = kit.project("source").await;
    let push = Uuid::now_v7();
    let input = json!({"input":{"request":push,"repository":project["repositories"][0]["id"],
        "commit":"ab".repeat(20),"target":"LINUX_X86_64"}});
    let missing = json!({"data":{"sourceBuildRecovery":null}});
    seed_push(&pool, &project, push).await;
    assert_eq!(kit.post(LOOKUP, input.clone()).await, missing);

    // The only submission is manual. Its request UUID equals the unrelated push job ID.
    let reply = kit.post(QUEUE, input.clone()).await;
    let queued = &reply["data"]["queueSourceBuild"];
    assert_eq!(queued["state"], "queued", "{reply}");
    let manual = Uuid::parse_str(queued["id"].as_str().unwrap()).unwrap();
    assert_ne!(manual, push);
    let found = json!({"data":{"sourceBuildRecovery":queued}});
    assert_eq!(kit.post(LOOKUP, input.clone()).await, found);
    refuse_agent(&kit, &input).await;
    changed_job(&kit, manual, &input, &missing).await;
    assert_eq!(kit.post(LOOKUP, input.clone()).await, found);

    // Even a misdirected manual binding must not turn push evidence into a receipt.
    sqlx::query("UPDATE jobs.source_build_submissions SET job=$1 WHERE request=$1 AND job=$2")
        .bind(push)
        .bind(manual)
        .execute(&pool)
        .await
        .unwrap();
    assert_eq!(kit.post(LOOKUP, input).await, missing);
    let ids: Vec<Uuid> = sqlx::query_scalar("SELECT job FROM jobs.source_build_submissions")
        .fetch_all(&pool)
        .await
        .unwrap();
    assert_eq!(ids, [push]);
    assert_eq!(
        sqlx::query_scalar::<_, i64>("SELECT count(*) FROM jobs.jobs")
            .fetch_one(&pool)
            .await
            .unwrap(),
        2
    );
}

// A terminal fixture only. No worker, signal delivery, automatic queue or status writer.
async fn seed_push(pool: &PgPool, project: &Value, push: Uuid) {
    sqlx::query(
        "INSERT INTO jobs.jobs (id,work_type,kind,os,architecture,project_id,forge,owner,name,
            parameters,limit_seconds,limit_idle_seconds,limit_memory_bytes,limit_disk_bytes,
            limit_orphan_seconds,state,created_at,state_changed_at,attempt,ended_at)
         VALUES ($1,'build','container','linux','x86_64',$2,'github','me','source',
            $3,3900,300,2147483648,22548578304,90,'done',now(),now(),1,now())",
    )
    .bind(push)
    .bind(Uuid::parse_str(project["id"].as_str().unwrap()).unwrap())
    .bind(
        json!({"recipe":"source_image_v1","commit":"ab".repeat(20),"target":"linux-x86_64",
        "strategy":"auto","trigger":"push","origin":"default_branch"}),
    )
    .execute(pool)
    .await
    .unwrap();
}

async fn refuse_agent(kit: &Kit, input: &Value) {
    let reply = kit
        .post(
            "mutation($i:ApiKeyInput!){createApiKey(input:$i){secret}}",
            json!({"i":{"name":"fixture","scope":"WRITE","madeFor":"AGENT",
            "expiresAt":crate::hub::start()+chrono::TimeDelta::days(1)}}),
        )
        .await;
    let key = reply["data"]["createApiKey"]["secret"].as_str().unwrap();
    let denied = kit.hub.post(Some(key), LOOKUP, input.clone()).await;
    assert_eq!(crate::hub::error(&denied).1, "FORBIDDEN");
    assert!(denied["data"]["sourceBuildRecovery"].is_null());
}

async fn changed_job(kit: &Kit, manual: Uuid, input: &Value, missing: &Value) {
    let change = "UPDATE jobs.jobs SET parameters=parameters || jsonb_build_object(
        'trigger',$2::text,'origin',$3::text),architecture=$4,limit_seconds=$5 WHERE id=$1";
    for (trigger, origin, arch, seconds) in [
        ("push", "other", "x86_64", 3900),
        ("operator", "default_branch", "x86_64", 3900),
        ("operator", "other", "aarch64", 3900),
        ("operator", "other", "x86_64", 3899),
    ] {
        let changed = sqlx::query(change)
            .bind(manual)
            .bind(trigger)
            .bind(origin)
            .bind(arch)
            .bind(seconds)
            .execute(&kit.pool)
            .await
            .unwrap();
        assert_eq!(changed.rows_affected(), 1);
        assert_eq!(
            &kit.post(LOOKUP, input.clone()).await,
            missing,
            "{trigger} {origin} {arch} {seconds}"
        );
    }
    sqlx::query(change)
        .bind(manual)
        .bind("operator")
        .bind("other")
        .bind("x86_64")
        .bind(3900)
        .execute(&kit.pool)
        .await
        .unwrap();
}
