//! Pin the exact configured generations of eligible disposable destinations.

use sqlx::PgConnection;
use uuid::Uuid;

use super::FixtureDestination;

pub(crate) async fn lock_reviewed_destinations(
    conn: &mut PgConnection,
    desired: &[Uuid],
) -> Result<Option<Vec<FixtureDestination>>, sqlx::Error> {
    let found: Vec<FixtureDestination> = sqlx::query_as(
        "SELECT channel_id, grant_id FROM notifications.threshold_fixture_destinations
         WHERE channel_id = ANY($1) ORDER BY channel_id FOR SHARE",
    )
    .bind(desired)
    .fetch_all(conn)
    .await?;
    Ok((found.len() == desired.len()).then_some(found))
}
