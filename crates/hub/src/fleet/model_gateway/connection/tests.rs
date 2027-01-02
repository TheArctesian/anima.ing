use std::net::Ipv4Addr;

use chrono::Utc;
use sqlx::PgPool;

use super::{Connecting, Connection, Error, all, connect, disconnect, is_name, key};
use crate::fleet::{
    credentials::test_vault,
    events::{Bus, ClientAddr, Operator, Trail},
    model_gateway::upstream::Upstream,
};

const KEY: &str = "a-key-only-for-this-test";

fn trail(bus: &Bus) -> Trail<'_> {
    let client = ClientAddr(Ipv4Addr::LOCALHOST.into());
    Trail::new(bus, (Operator::hub(), client), Utc::now())
}

async fn connected(pool: &PgPool, name: &str) -> Result<Connection, Error> {
    let bus = Bus::new(16);
    let asked = Connecting {
        name,
        upstream: Upstream::openai_compatible("https://api.example.com/v1").unwrap(),
        key: KEY,
        agreed: true,
    };
    let mut tx = pool.begin().await.unwrap();
    let done = connect(&mut tx, &test_vault(), asked, (trail(&bus), Utc::now())).await;
    if done.is_ok() {
        tx.commit().await.unwrap();
    }
    done
}

#[test]
fn a_name_is_the_first_part_of_a_model_name() {
    for name in ["deepinfra", "my-bedrock", "a", "0"] {
        assert!(is_name(name), "{name}");
    }
    let long = "a".repeat(33);
    for name in ["", "-a", "a-", "a/b", "A", "a b", long.as_str()] {
        assert!(!is_name(name), "{name}");
    }
}

#[sqlx::test(migrator = "crate::MIGRATIONS")]
async fn mgw_005_the_key_is_in_no_column_and_no_log_as_text(pool: PgPool) {
    let connection = connected(&pool, "example").await.unwrap();
    assert_eq!(connection.models, Vec::<String>::new());

    let text: String = sqlx::query_scalar(
        "SELECT concat((SELECT string_agg(u::text, ' ') FROM model_gateway.upstreams u), \
         (SELECT string_agg(s::text || encode(s.ciphertext, 'escape'), ' ') \
          FROM credentials.source_secrets s), \
         (SELECT string_agg(a::text, ' ') FROM events.audit_log a), \
         (SELECT string_agg(e::text, ' ') FROM events.event_log e))",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert!(text.contains("example"), "the scan sees the rows");
    assert!(!text.contains(KEY));

    let opened = key(&pool, &test_vault(), &connection).await.unwrap();
    assert_eq!(opened.expose(), KEY.as_bytes());
}

#[sqlx::test(migrator = "crate::MIGRATIONS")]
async fn mgw_018_a_row_that_was_moved_to_a_different_host_gives_no_key(pool: PgPool) {
    connected(&pool, "example").await.unwrap();
    sqlx::query("UPDATE model_gateway.upstreams SET place = 'https://evil.example/v1/'")
        .execute(&pool)
        .await
        .unwrap();
    let moved = all(&pool).await.unwrap().pop().unwrap();
    let refused = key(&pool, &test_vault(), &moved).await.err();
    assert!(matches!(refused, Some(Error::KeyElsewhere)));
}

#[sqlx::test(migrator = "crate::MIGRATIONS")]
async fn a_name_is_used_once_and_a_disconnect_removes_the_key(pool: PgPool) {
    connected(&pool, "example").await.unwrap();
    let twice = connected(&pool, "example").await.err();
    assert!(matches!(twice, Some(Error::NameTaken)));

    let bus = Bus::new(16);
    let mut tx = pool.begin().await.unwrap();
    disconnect(&mut tx, "example", trail(&bus)).await.unwrap();
    tx.commit().await.unwrap();
    assert!(all(&pool).await.unwrap().is_empty());
    let keys: i64 = sqlx::query_scalar("SELECT count(*) FROM credentials.source_secrets")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(keys, 0);
}
