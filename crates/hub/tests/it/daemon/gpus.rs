//! K8 Section 4, R-098 b and f, MET-002, MET-006: a batch's `gpus` and its largest values.

use axum::http::StatusCode;
use chrono::TimeDelta;
use serde_json::{Value, json};
use sqlx::PgPool;

use super::{
    batches::{aggregates, batch, gpus_of, point, samples_of, series_of},
    harness::{Daemons, PVE_01, pushing_now},
};

fn gpu(index: u8, vendor: &str, has_vram: bool) -> Value {
    json!({ "index": index, "name": format!("GPU {index}"), "vendor": vendor, "hasVram": has_vram })
}

fn gpu_batch(at: chrono::DateTime<chrono::Utc>, indexes: &[u8], gpus: Option<Value>) -> Value {
    let series: Vec<Value> = indexes
        .iter()
        .map(|index| json!({ "kind": "gpu_percent", "gpu": index }))
        .collect();
    let means: Vec<f64> = indexes
        .iter()
        .map(|index| f64::from(*index) + 1.0)
        .collect();
    let mut pushed = batch(PVE_01, json!(series), vec![point(at, json!(means))]);
    if let Some(gpus) = gpus {
        pushed["gpus"] = gpus;
    }
    pushed
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../fixtures", scripts("devices"))
)]
async fn r_098_b_gpus_present_replace_the_set_absent_keep_it_and_empty_clears_it(pool: PgPool) {
    let now = pushing_now(&pool).await;
    let daemons = Daemons::at(&pool, now).await;
    let token = daemons.token_for(PVE_01).await;
    let at = |step: i64| now - TimeDelta::seconds(40 - 10 * step);
    let both = json!([gpu(0, "nvidia", true), gpu(1, "amd", true)]);
    let pushes = [
        (gpu_batch(at(0), &[0, 1], Some(both)), vec![0, 1]),
        (gpu_batch(at(1), &[0, 1], None), vec![0, 1]),
        (
            gpu_batch(at(2), &[0], Some(json!([gpu(0, "nvidia", true)]))),
            vec![0],
        ),
        (gpu_batch(at(3), &[0], Some(json!([]))), vec![]),
    ];
    for (pushed, expected) in pushes {
        assert_eq!(
            daemons.push(&token, &pushed).await.0,
            StatusCode::NO_CONTENT
        );
        assert_eq!(gpus_of(&pool, PVE_01).await, expected, "{pushed}");
    }
    assert_eq!(
        series_of(&pool, PVE_01).await,
        [
            ("gpu_percent".to_owned(), "0".to_owned(), Some(0)),
            ("gpu_percent".to_owned(), "1".to_owned(), Some(1)),
        ]
    );
    assert_eq!(samples_of(&pool, PVE_01).await, 6);
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../fixtures", scripts("devices"))
)]
async fn r_098_b_the_wire_vendor_and_vram_reach_the_stored_gpu(pool: PgPool) {
    let now = pushing_now(&pool).await;
    let daemons = Daemons::at(&pool, now).await;
    let token = daemons.token_for(PVE_01).await;
    let gpus = json!([
        gpu(0, "nvidia", true),
        gpu(1, "amd", true),
        gpu(2, "intel", false),
        gpu(3, "apple", false),
    ]);
    let pushed = gpu_batch(now, &[0], Some(gpus));
    assert_eq!(
        daemons.push(&token, &pushed).await.0,
        StatusCode::NO_CONTENT
    );
    let stored: Vec<(i32, String, String, bool)> = sqlx::query_as(
        "SELECT index, name, vendor, has_vram FROM metrics.gpus WHERE device_id = $1::uuid \
         ORDER BY index",
    )
    .bind(PVE_01)
    .fetch_all(&pool)
    .await
    .unwrap();
    let expected: Vec<(i32, String, String, bool)> = [
        ("nvidia", true),
        ("amd", true),
        ("intel", false),
        ("apple", false),
    ]
    .iter()
    .zip(0..)
    .map(|((vendor, vram), index)| (index, format!("GPU {index}"), (*vendor).to_owned(), *vram))
    .collect();
    assert_eq!(stored, expected);
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../fixtures", scripts("devices"))
)]
async fn met_002_the_largest_finite_values_fold_into_the_aggregates_without_overflow(pool: PgPool) {
    let now = pushing_now(&pool).await;
    let daemons = Daemons::at(&pool, now).await;
    let token = daemons.token_for(PVE_01).await;
    let series = json!([{ "kind": "memory_bytes" }]);
    let at = |back: i64| now - TimeDelta::seconds(back);
    let first = batch(
        PVE_01,
        series.clone(),
        vec![
            point(at(20), json!([f64::MAX])),
            point(at(10), json!([f64::MAX])),
        ],
    );
    let second = batch(PVE_01, series, vec![point(at(0), json!([f64::MAX]))]);
    assert_eq!(daemons.push(&token, &first).await.0, StatusCode::NO_CONTENT);
    let answer = daemons.push(&token, &second).await;
    assert_eq!(answer.0, StatusCode::NO_CONTENT, "{}", answer.1);
    for table in ["minute", "hour", "day"] {
        let count: i32 = aggregates(&pool, table, PVE_01, "memory_bytes")
            .await
            .iter()
            .map(|row| {
                assert!(row.0.is_finite() && row.0 <= f64::MAX, "{table}: {row:?}");
                assert_eq!(row.2, f64::MAX, "{table}");
                row.3
            })
            .sum();
        assert_eq!(count, 3, "{table}");
    }
}
