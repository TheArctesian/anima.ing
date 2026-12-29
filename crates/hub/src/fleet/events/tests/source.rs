//! VPN-010, VPN-011, K1 `EventSource`.

use sqlx::PgPool;

#[sqlx::test(migrator = "crate::MIGRATIONS")]
async fn vpn_010_the_event_log_accepts_source_vpn_and_still_the_others(pool: PgPool) {
    sqlx::query("select events.ensure_day_partition('event_log', now())")
        .execute(&pool)
        .await
        .unwrap();
    let insert = |source: &str| {
        format!(
            "insert into events.event_log (id, at, severity, source, message) \
             values (gen_random_uuid(), now(), 'warning', '{source}', 'm')"
        )
    };

    for source in [
        "check",
        "session",
        "device",
        "access",
        "hub",
        "metrics",
        "notification",
        "vpn",
    ] {
        let inserted = sqlx::query(&insert(source)).execute(&pool).await;
        assert!(inserted.is_ok(), "{source}");
    }
    let refused = sqlx::query(&insert("mail"))
        .execute(&pool)
        .await
        .unwrap_err();
    let code = refused
        .as_database_error()
        .and_then(sqlx::error::DatabaseError::code);
    assert_eq!(code.as_deref(), Some("23514"));
}
