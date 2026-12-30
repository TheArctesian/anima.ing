//! The query of the periods, on the defaults that the schema seeds (HUB-005, DB-011, D-25).

use sqlx::PgPool;

use super::harness::{retention as listed, schema_for};

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn hub_005_the_query_lists_every_subject_in_enum_order_with_its_range(pool: PgPool) {
    let rows = listed(&schema_for(&pool)).await;
    let summary: Vec<_> = rows
        .iter()
        .map(|row| {
            let number = |key: &str| row[key].as_i64().unwrap();
            (
                row["subject"].as_str().unwrap().to_owned(),
                [
                    number("days"),
                    number("minDays"),
                    number("maxDays"),
                    number("defaultDays"),
                ],
            )
        })
        .collect();
    let expected = [
        ("HEARTBEATS", [30, 1, 400, 30]),
        ("METRICS", [30, 1, 400, 30]),
        ("EVENTS", [90, 30, 365, 90]),
        ("DELIVERIES", [30, 7, 365, 30]),
    ];
    assert_eq!(summary, expected.map(|(s, d)| (s.to_owned(), d)));
}
