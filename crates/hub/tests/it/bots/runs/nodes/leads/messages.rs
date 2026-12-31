//! The messages of the person to the lead (WKS-048).

use sqlx::PgPool;

use super::{Desk, RUNNER};

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../../../fixtures", scripts("devices"))
)]
async fn wks_048_a_message_is_bounded_and_needs_a_lead(pool: PgPool) {
    let led = Desk::new(&pool, true).await;
    for text in [" ".to_owned(), "a".repeat(2001)] {
        let refused = led.tell(&text).await;
        assert_eq!(
            refused["errors"][0]["extensions"]["code"], "VALIDATION",
            "{refused}"
        );
    }
    for _ in 0..20 {
        assert!(led.tell("One more.").await["errors"].is_null());
    }
    let full = led.tell("One more.").await;
    assert_eq!(
        full["errors"][0]["extensions"]["code"], "VALIDATION",
        "{full}"
    );
    sqlx::query("UPDATE workstreams.workstreams SET lead_bot_id = NULL")
        .execute(&pool)
        .await
        .unwrap();
    let nobody = led.tell("Hello.").await;
    assert_eq!(
        nobody["errors"][0]["extensions"]["fields"][0]["field"], "workstream",
        "{nobody}"
    );
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../../../fixtures", scripts("devices"))
)]
async fn wks_048_a_message_whose_run_never_started_waits_again(pool: PgPool) {
    let led = Desk::new(&pool, true).await;
    assert!(led.tell("Start.").await["errors"].is_null());
    led.wakes(1).await;
    assert_eq!(led.scene.round(2).await.started, 1);
    sqlx::query("UPDATE agent_threads.launches SET deadline = clock_timestamp()")
        .execute(&pool)
        .await
        .unwrap();
    assert_eq!(led.scene.round(3).await.ended, 1);
    let waits: i64 =
        sqlx::query_scalar("SELECT count(*) FROM workstreams.messages WHERE given_at IS NULL")
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(waits, 1);
    assert_eq!(led.wakes(8).await, 0, "the computer just did not start it");
    assert_eq!(led.wakes(65).await, 1);
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../../../fixtures", scripts("devices"))
)]
async fn wks_048_a_message_that_a_run_read_is_not_given_again_when_its_thread_is_taken_away(
    pool: PgPool,
) {
    let led = Desk::new(&pool, true).await;
    assert!(led.tell("Start.").await["errors"].is_null());
    led.wakes(1).await;
    assert_eq!(led.scene.round(2).await.started, 1);
    led.ran(RUNNER).await;
    sqlx::query("UPDATE agent_threads.launches SET withdrawn = true")
        .execute(&pool)
        .await
        .unwrap();
    assert_eq!(led.scene.round(3).await.ended, 1);
    let given: bool = sqlx::query_scalar("SELECT given_at IS NOT NULL FROM workstreams.messages")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert!(given);
    assert_eq!(led.wakes(120).await, 0);
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../../../fixtures", scripts("devices"))
)]
async fn wks_048_a_computer_that_took_a_run_and_went_away_does_not_hold_the_lead(pool: PgPool) {
    let led = Desk::new(&pool, true).await;
    led.wakes(1).await;
    assert_eq!(led.scene.round(2).await.started, 1);
    led.node.claim().await;
    assert_eq!(led.scene.round(3).await.ended, 0);
    sqlx::query("UPDATE agent_threads.launches SET deadline = clock_timestamp()")
        .execute(&pool)
        .await
        .unwrap();
    assert_eq!(led.scene.round(4).await.ended, 1);
    assert_eq!(led.wakes(10).await, 0, "the computer just did not start it");
    assert_eq!(led.wakes(65).await, 1);
}
