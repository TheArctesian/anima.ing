//! Feed the runtime endpoint, then query the user-visible estimates.
use super::super::model_address::issued;
use super::*;
use uuid::Uuid;

async fn copy(pool: &PgPool) -> Uuid {
    sqlx::query_scalar(
        "INSERT INTO compute.copies (id,device_id,variant_id,model,tag,format,quantisation,
           repository,revision,size_bytes,files,pull_job_id,created_at)
         SELECT gen_random_uuid(), $1, id,'qwen3',tag,format,quantisation,repository,revision,
           5368709120,1,gen_random_uuid(),now() FROM compute.variants WHERE tag='small'
         RETURNING id",
    )
    .bind(PVE_01.parse::<Uuid>().unwrap())
    .fetch_one(pool)
    .await
    .unwrap()
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../fixtures", scripts("devices"))
)]
async fn fit_005_learns_from_valid_usage_only_on_the_serving_machine(pool: PgPool) {
    seed_library(&pool).await;
    machines(&pool).await;
    let now = pushing_now(&pool).await;
    let mut hub = Daemons::served(&pool, now).await;
    let credential = issued(&hub).await;
    let id = copy(&pool).await;
    let before = fits(&hub, "qwen3", &Value::Null).await;
    let mut records = Vec::new();
    for (outcome, tokens, decode) in [
        ("done", 32, Some(4000)),
        ("done", 32, None),
        ("done", 32, Some(120)),
        ("done", 4, Some(300)),
        ("cancelled", 32, Some(300)),
        ("failed", 32, Some(300)),
        ("done", 32, Some(9000)),
        ("done", 32, Some(6100)),
        ("done", 32, Some(0)),
    ] {
        records.push(json!({
            "id":Uuid::now_v7(),"startedAt":now-TimeDelta::seconds(10),
            "model":"qwen3","node":PVE_01,"choice":"loaded","outcome":outcome,
            "resolved":{"model":"qwen3","tag":"small","copy":id},
            "durationMs":7000,"firstByteMs":3000,"waitedMs":2000,"outputTokens":tokens,
            "decodeMs":decode,"endpoint":"chat_completions"
        }));
    }
    // A receipt from a split is still remote after the lease is gone.
    let placement = json!({"engine":"llama.cpp","backend":"cuda","release":"b13146",
        "load":Uuid::now_v7(),"context":4096,"localLayers":5,"peerLayers":22,"peer":Uuid::now_v7()});
    for (version, dispatch) in [(1, placement.clone()), (1, Value::Null), (2, placement)] {
        let mut record = records[0].clone();
        record["id"] = json!(Uuid::now_v7());
        record["placementVersion"] = json!(version);
        record["dispatch"] = dispatch;
        records.push(record);
    }
    let mut delayed = records[0].clone();
    delayed["id"] = json!(Uuid::now_v7());
    delayed["startedAt"] = json!(now - TimeDelta::hours(1));
    records.push(delayed);
    let query = "mutation($records:[ModelUseInput!]!){reportModelUse(records:$records)}";
    for _ in 0..2 {
        let reply = hub
            .graphql(Some(&credential), query, json!({"records":records}))
            .await;
        assert_eq!(reply["data"]["reportModelUse"], true, "{reply}");
    }
    let counts:(i64,i64)=sqlx::query_as("SELECT COUNT(dispatch), COUNT(local_decode_ms) FROM compute.model_address_uses WHERE copy_id=$1")
        .bind(id).fetch_one(&pool).await.unwrap();
    assert_eq!(counts, (1, 3));
    let after = fits(&hub, "qwen3", &Value::Null).await;
    let speed = |answer: &Value| row(answer, "pve-01", "small")["speed"].clone();
    assert!(
        speed(&after)["basis"]
            .as_str()
            .unwrap()
            .contains("3 local runs"),
        "{after}"
    );
    assert!(speed(&after)["low"].as_f64().unwrap() < speed(&before)["low"].as_f64().unwrap());
    for (host, tag) in [("docker-host", "small"), ("pve-01", "large")] {
        assert_eq!(row(&before, host, tag), row(&after, host, tag));
    }
    assert!(
        speed(&after)["basis"]
            .as_str()
            .unwrap()
            .contains("median 8.00 tokens/s")
    );
    hub.clock.advance(TimeDelta::days(15));
    hub.operator = hub.sign_in().await;
    assert_eq!(
        speed(&before),
        speed(&fits(&hub, "qwen3", &Value::Null).await)
    );
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../fixtures", scripts("devices"))
)]
async fn fit_005_only_exact_local_rustingstrata_receipts_inform_the_speed(pool: PgPool) {
    seed_library(&pool).await;
    machines(&pool).await;
    let now = pushing_now(&pool).await;
    let hub = Daemons::served(&pool, now).await;
    let credential = issued(&hub).await;
    let id = copy(&pool).await;
    let mut records = Vec::new();
    for (backend, release, peer) in [
        ("cuda", "1.8.5", None),
        ("cuda", "1.8.5", None),
        ("cuda", "1.8.5", None),
        ("cuda", "1.8.50", None),
        ("metal", "1.8.5", None),
        ("cuda", "1.8.5", Some(Uuid::now_v7())),
    ] {
        records.push(json!({
            "id":Uuid::now_v7(),"startedAt":now-TimeDelta::seconds(10),
            "model":"qwen3","node":PVE_01,"choice":"loaded","outcome":"done",
            "resolved":{"model":"qwen3","tag":"small","copy":id},
            "durationMs":7000,"firstByteMs":3000,"waitedMs":2000,"outputTokens":32,
            "decodeMs":4000,"endpoint":"chat_completions","placementVersion":1,
            "dispatch":{"engine":"rustingstrata","backend":backend,"release":release,
                "load":Uuid::now_v7(),"context":4096,"localLayers":5,
                "peerLayers":i32::from(peer.is_some()),"peer":peer}
        }));
    }
    let query = "mutation($records:[ModelUseInput!]!){reportModelUse(records:$records)}";
    let reply = hub
        .graphql(Some(&credential), query, json!({"records":records}))
        .await;
    assert_eq!(reply["data"]["reportModelUse"], true, "{reply}");
    let counts: (i64, i64, i64) = sqlx::query_as(
        "SELECT COUNT(*), COUNT(dispatch), COUNT(local_decode_ms)
        FROM compute.model_address_uses WHERE copy_id=$1",
    )
    .bind(id)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(counts, (6, 3, 3));
    let after = fits(&hub, "qwen3", &Value::Null).await;
    let local = row(&after, "pve-01", "small");
    let basis = local["speed"]["basis"].as_str().unwrap();
    assert!(basis.contains("3 local runs"), "{basis}");
    assert!(basis.contains("rustingstrata 1.8.5 on cuda"), "{basis}");
    assert!(basis.contains("median 8.00 tokens/s"), "{basis}");
}
