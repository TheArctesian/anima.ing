/// A2t test only. Compare the enrollment lifetime without returning any daemon material.
#[cfg(test)]
pub(crate) async fn staging_enrollment(
    conn: &mut sqlx::PgConnection,
    device: crate::ids::DeviceId,
    generation: uuid::Uuid,
    now: chrono::DateTime<chrono::Utc>,
) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT EXISTS(SELECT FROM metrics.daemons
         WHERE device_id=$1 AND threshold_enrollment_generation=$2 AND expires_at > $3)",
    )
    .bind(device)
    .bind(generation)
    .bind(now)
    .fetch_one(conn)
    .await
}

#[sqlx::test(
    migrator = "crate::MIGRATIONS",
    fixtures(path = "../../../../../tests/fixtures", scripts("devices"))
)]
async fn a2t_renewal_is_distinct_from_replacement(pool: sqlx::PgPool) {
    use daemon_core::wire::DaemonToken;
    let device = "0190a000-0000-7000-8002-000000000002".parse().unwrap();
    let now: chrono::DateTime<chrono::Utc> = "2030-01-01T00:00:00Z".parse().unwrap();
    let until = now + chrono::TimeDelta::hours(1);
    let mut db = pool.acquire().await.unwrap();
    let [old, next, fresh] = [1, 2, 3].map(|seed| DaemonToken::from_random([seed; 32]).hash());
    let read = "SELECT threshold_enrollment_generation FROM metrics.daemons WHERE device_id=$1";
    super::replace_token(&mut db, device, old, until)
        .await
        .unwrap();
    let before = sqlx::query_scalar(read)
        .bind(device)
        .fetch_one(&mut *db)
        .await
        .unwrap();
    assert!(
        staging_enrollment(&mut db, device, before, now)
            .await
            .unwrap()
    );
    assert!(
        !staging_enrollment(&mut db, device, before, until)
            .await
            .unwrap()
    );
    let renewed = super::set_next(&mut db, old, next, (now, until))
        .await
        .unwrap();
    assert_eq!(renewed, Some(device));
    assert_eq!(super::holder(&pool, next, now).await.unwrap(), Some(device));
    assert!(
        staging_enrollment(&mut db, device, before, now)
            .await
            .unwrap()
    );
    super::replace_token(&mut db, device, fresh, until)
        .await
        .unwrap();
    assert!(
        !staging_enrollment(&mut db, device, before, now)
            .await
            .unwrap()
    );
    let after = sqlx::query_scalar(read)
        .bind(device)
        .fetch_one(&mut *db)
        .await
        .unwrap();
    assert!(
        staging_enrollment(&mut db, device, after, now)
            .await
            .unwrap()
    );
    super::revoke(&mut db, device).await.unwrap();
    assert!(
        !staging_enrollment(&mut db, device, after, now)
            .await
            .unwrap()
    );
}
