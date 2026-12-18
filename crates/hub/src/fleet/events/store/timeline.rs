//! Aggregate before pagination. Bounds use millisecond precision for browser selections.
use super::EventFilter;
use async_graphql::SimpleObject;
use chrono::{DateTime, Utc};
use sqlx::PgPool;

#[derive(SimpleObject, sqlx::FromRow)]
pub(in crate::fleet::events) struct EventBin {
    start: DateTime<Utc>,
    end: DateTime<Utc>,
    info: i32,
    warning: i32,
    error: i32,
}

pub(in crate::fleet::events) async fn counts(
    db: &PgPool,
    filter: &EventFilter,
    now: DateTime<Utc>,
) -> Result<Vec<EventBin>, sqlx::Error> {
    let levels = filter
        .severities
        .as_ref()
        .map(|v| v.iter().map(|s| s.as_str()).collect::<Vec<_>>());
    let sources = filter
        .sources
        .as_ref()
        .map(|v| v.iter().map(|s| s.as_str()).collect::<Vec<_>>());
    sqlx::query_as(r#"
      WITH matched AS NOT MATERIALIZED (
        SELECT at,severity FROM events.event_log
        WHERE ($1::text[] IS NULL OR severity=ANY($1))
          AND ($2::text[] IS NULL OR source=ANY($2))
          AND ($3::uuid IS NULL OR device_id=$3)
          AND ($4::timestamptz IS NULL OR at >= $4)
          AND ($5::text IS NULL OR strpos(lower(message || ' ' || coalesce(device_name,'')),lower($5))>0)
          AND at < $6::timestamptz
      ), bounds AS (
        SELECT coalesce($4,date_trunc('milliseconds',min(at))) AS lo, $6 AS hi FROM matched
      ), steps AS (
        SELECT *, greatest(1,ceil(extract(epoch FROM (hi-lo))*1000/60)) * interval '1 millisecond' AS step FROM bounds
      ), totals AS (
        SELECT date_bin(step,at,lo) AS t,
          count(*) FILTER (WHERE severity='info')::int AS info,
          count(*) FILTER (WHERE severity='warning')::int AS warning,
          count(*) FILTER (WHERE severity='error')::int AS error
        FROM matched CROSS JOIN steps GROUP BY 1
      )
      SELECT tick AS start, least(tick+step,hi) AS "end",
        coalesce(info,0) AS info,coalesce(warning,0) AS warning,coalesce(error,0) AS error
      FROM steps CROSS JOIN LATERAL generate_series(lo,hi,step) AS tick
      LEFT JOIN totals ON t=tick WHERE tick<hi ORDER BY tick"#)
    .bind(levels).bind(sources).bind(filter.device).bind(filter.since).bind(filter.text.as_deref())
    .bind(filter.until.unwrap_or(now)).fetch_all(db).await
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fleet::events::{
        ActorKind, Bus, NewEvent, Severity, Source, record, store::list_events,
    };
    #[sqlx::test(migrator = "crate::MIGRATIONS")]
    async fn workspace_interval_counts_beyond_first_page(db: PgPool) {
        let now = DateTime::from_timestamp_millis(Utc::now().timestamp_millis()).unwrap();
        let bus = Bus::new(1);
        let mut conn = db.acquire().await.unwrap();
        for second in 0..=5 {
            record(
                &mut conn,
                &bus,
                now + chrono::TimeDelta::seconds(second),
                NewEvent {
                    severity: Severity::Warning,
                    source: Source::Hub,
                    device: None,
                    message: "sample".into(),
                    actor: ActorKind::Hub,
                },
            )
            .await
            .unwrap();
        }
        drop(conn);
        let filter = EventFilter {
            since: Some(now),
            until: Some(now + chrono::TimeDelta::seconds(5)),
            text: Some("SAMPLE".into()),
            ..EventFilter::default()
        };
        let bins = counts(&db, &filter, now).await.unwrap();
        assert_eq!(bins.iter().map(|bin| bin.warning).sum::<i32>(), 5);
        assert_eq!(list_events(&db, &filter, None, 1).await.unwrap().len(), 1);
        assert_eq!(list_events(&db, &filter, None, 20).await.unwrap().len(), 5);
    }
}
