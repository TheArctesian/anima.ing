//! The points of a device's series over a window, from one aggregate table (MET-003, D-7).

use chrono::{DateTime, Utc};
use sqlx::PgPool;

use super::rows::{ChartRow, chart_of};
use crate::{
    fleet::metrics::{
        Error, MetricSeries,
        range::{Resolution, Window},
    },
    ids::DeviceId,
};

/// Each row weighs by its share of the bin's samples, so a large average cannot overflow a sum.
/// Bins align to 2000-01-01 UTC, so 10-minute and hourly bins start on the clock.
/// A GPU series carries its GPU's stored name for the label (R-099).
macro_rules! chart {
    ($table:literal) => {
        concat!(
            "SELECT series_id, kind, label, gpu_index, gpu_name, at, \
                    SUM(avg * weight) AS value, MIN(min) AS min, MAX(max) AS max \
             FROM (SELECT s.id AS series_id, s.kind, s.label, s.gpu_index, g.name AS gpu_name, \
                    date_bin(make_interval(secs => $4), a.bucket, \
                             TIMESTAMPTZ '2000-01-01 00:00:00+00') AS at, \
                    a.avg, a.min, a.max, \
                    a.count::float8 / SUM(a.count) OVER (PARTITION BY s.id, \
                        date_bin(make_interval(secs => $4), a.bucket, \
                                 TIMESTAMPTZ '2000-01-01 00:00:00+00')) AS weight \
                 FROM metrics.series s \
                 LEFT JOIN metrics.gpus g \
                     ON g.device_id = s.device_id AND g.index = s.gpu_index \
                 JOIN metrics.",
            $table,
            " a ON a.series_id = s.id \
                 WHERE s.device_id = $1 AND a.bucket >= $2 AND a.bucket <= $3) bins \
             GROUP BY series_id, kind, label, gpu_index, gpu_name, at \
             ORDER BY kind, label, series_id, at"
        )
    };
}

const fn chart_sql(resolution: Resolution) -> &'static str {
    match resolution {
        Resolution::Minute => chart!("minute"),
        Resolution::Hour => chart!("hour"),
    }
}

pub(in crate::fleet::metrics) async fn chart(
    db: &PgPool,
    device: DeviceId,
    window: Window,
) -> Result<Vec<MetricSeries>, Error> {
    let rows: Vec<ChartRow> = sqlx::query_as(chart_sql(window.resolution))
        .bind(device)
        .bind(window.start)
        .bind(window.end)
        .bind(window.bin.as_seconds_f64())
        .fetch_all(db)
        .await?;
    chart_of(rows)
}

/// How many minutes of the processor are known, and the average of the busiest one.
pub(in crate::fleet::metrics) async fn processor_minutes(
    db: &PgPool,
    device: DeviceId,
    (since, until): (DateTime<Utc>, DateTime<Utc>),
) -> Result<(i64, Option<f64>), Error> {
    Ok(sqlx::query_as(
        "SELECT count(*), max(m.avg) FROM metrics.series s \
         JOIN metrics.minute m ON m.series_id = s.id \
         WHERE s.device_id = $1 AND s.kind = 'cpu_percent' AND s.label = '' \
           AND m.bucket >= $2 AND m.bucket <= $3",
    )
    .bind(device)
    .bind(since)
    .bind(until)
    .fetch_one(db)
    .await?)
}
