use std::net::IpAddr;

use chrono::{DateTime, Utc};
use sqlx::{PgConnection, PgExecutor};

use super::{
    Error,
    model::{EndReason, Protocol, Session, SessionEnd, SessionFilter},
    page::{Cursor, Page, split_page},
    quality::QualityNumbers,
};
use crate::{
    fleet::events::{Actor, ClientAddr, Operator},
    ids::{DeviceId, OperatorId, SessionId},
};

const SESSION_COLUMNS: &str = "id, device_id, device_name, protocol, operator_id, operator_name, \
                               client_addr, started_at, ended_at, end_reason, quality_reports, \
                               mean_hub_round_trip_ms, mean_gateway_round_trip_ms, \
                               mean_processing_lag_ms, mean_frames_per_second, \
                               mean_dropped_frames_per_second, mean_bytes_per_second";

#[derive(sqlx::FromRow)]
struct SessionRow {
    id: SessionId,
    device_id: Option<DeviceId>,
    device_name: String,
    protocol: String,
    operator_id: OperatorId,
    operator_name: String,
    client_addr: IpAddr,
    started_at: DateTime<Utc>,
    ended_at: Option<DateTime<Utc>>,
    end_reason: Option<String>,
    #[sqlx(flatten)]
    summary: SummaryRow,
}

/// The summary columns of migration 0680 (CMD-043); all null when no number was heard.
#[derive(sqlx::FromRow)]
struct SummaryRow {
    quality_reports: Option<i32>,
    mean_hub_round_trip_ms: Option<f64>,
    mean_gateway_round_trip_ms: Option<f64>,
    mean_processing_lag_ms: Option<f64>,
    mean_frames_per_second: Option<f64>,
    mean_dropped_frames_per_second: Option<f64>,
    mean_bytes_per_second: Option<f64>,
}

impl SummaryRow {
    fn numbers(self) -> Option<QualityNumbers> {
        let reports = u32::try_from(self.quality_reports?).unwrap_or(0);
        Some(QualityNumbers {
            hub_round_trip_ms: self.mean_hub_round_trip_ms,
            gateway_round_trip_ms: self.mean_gateway_round_trip_ms,
            processing_lag_ms: self.mean_processing_lag_ms,
            frames_per_second: self.mean_frames_per_second,
            dropped_frames_per_second: self.mean_dropped_frames_per_second,
            bytes_per_second: self.mean_bytes_per_second,
            reports,
        })
    }
}

#[derive(Debug, thiserror::Error)]
#[error("session row has ended_at and end_reason out of step")]
struct HalfEnded;

fn decode<E: std::error::Error + Send + Sync + 'static>(error: E) -> sqlx::Error {
    sqlx::Error::Decode(Box::new(error))
}

impl TryFrom<SessionRow> for Session {
    type Error = sqlx::Error;

    fn try_from(row: SessionRow) -> Result<Self, sqlx::Error> {
        let end = match (row.ended_at, row.end_reason) {
            (None, None) => None,
            (Some(at), Some(reason)) => Some(SessionEnd {
                at,
                reason: reason.parse::<EndReason>().map_err(decode)?,
            }),
            _ => return Err(decode(HalfEnded)),
        };
        Ok(Self {
            id: row.id,
            device: row.device_id,
            device_name: row.device_name,
            protocol: row.protocol.parse::<Protocol>().map_err(decode)?,
            operator: row.operator_id,
            operator_name: row.operator_name,
            client: row.client_addr,
            started_at: row.started_at,
            end,
            summary: row.summary.numbers(),
        })
    }
}

pub(super) async fn page<'e>(
    db: impl PgExecutor<'e>,
    filter: SessionFilter,
    size: usize,
    after: Option<Cursor>,
) -> Result<Page<Session>, Error> {
    let limit = i64::try_from(size).unwrap_or(i64::MAX).saturating_add(1);
    let rows: Vec<SessionRow> = sqlx::query_as(&format!(
        "select {SESSION_COLUMNS} from sessions.sessions \
         where ($1::uuid is null or device_id = $1) \
           and ($2::boolean is null or (ended_at is null) = $2) \
           and ($3::timestamptz is null or (started_at, id) < ($3, $4::uuid)) \
         order by started_at desc, id desc limit $5"
    ))
    .bind(filter.device)
    .bind(filter.live)
    .bind(after.map(|cursor| cursor.started_at))
    .bind(after.map(|cursor| cursor.id))
    .bind(limit)
    .fetch_all(db)
    .await?;
    let sessions = rows
        .into_iter()
        .map(Session::try_from)
        .collect::<Result<Vec<_>, _>>()?;
    Ok(split_page(sessions, size))
}

pub(super) struct NewSession<'a> {
    pub(super) id: SessionId,
    pub(super) device: DeviceId,
    pub(super) device_name: &'a str,
    pub(super) protocol: Protocol,
    pub(super) operator: &'a Operator,
    pub(super) client: IpAddr,
    pub(super) started_at: DateTime<Utc>,
}

pub(super) async fn insert<'e>(
    db: impl PgExecutor<'e>,
    new: &NewSession<'_>,
) -> Result<Session, Error> {
    let row: SessionRow = sqlx::query_as(&format!(
        "insert into sessions.sessions (id, device_id, device_name, protocol, operator_id, \
                operator_name, client_addr, started_at) \
         values ($1, $2, $3, $4, $5, $6, $7, $8) returning {SESSION_COLUMNS}"
    ))
    .bind(new.id)
    .bind(new.device)
    .bind(new.device_name)
    .bind(new.protocol.as_str())
    .bind(new.operator.id)
    .bind(&new.operator.name)
    .bind(new.client)
    .bind(new.started_at)
    .fetch_one(db)
    .await?;
    Ok(Session::try_from(row)?)
}

/// Starts on one device count its live rows one at a time (RA-036).
/// A hash collision only makes two starts wait on each other, never lets one through.
pub(super) async fn lock_starts(conn: &mut PgConnection, device: DeviceId) -> Result<(), Error> {
    sqlx::query("select pg_advisory_xact_lock(hashtextextended('sessions.start:' || $1::text, 0))")
        .bind(device)
        .execute(conn)
        .await?;
    Ok(())
}

pub(super) async fn live_count<'e>(
    db: impl PgExecutor<'e>,
    device: DeviceId,
) -> Result<i64, Error> {
    let count = sqlx::query_scalar(
        "select count(*) from sessions.sessions where device_id = $1 and ended_at is null",
    )
    .bind(device)
    .fetch_one(db)
    .await?;
    Ok(count)
}

/// Every live session of the hub, of each operator and each device (UPD-003).
pub(super) async fn live_total<'e>(db: impl PgExecutor<'e>) -> Result<i64, Error> {
    let count = sqlx::query_scalar("select count(*) from sessions.sessions where ended_at is null")
        .fetch_one(db)
        .await?;
    Ok(count)
}

pub(super) async fn live_ids(
    conn: &mut PgConnection,
    device: DeviceId,
) -> Result<Vec<SessionId>, Error> {
    Ok(sqlx::query_scalar(
        "select id from sessions.sessions where device_id = $1 and ended_at is null order by id",
    )
    .bind(device)
    .fetch_all(conn)
    .await?)
}

/// A clock that stepped back cannot leave the row live (MV-003).
pub(super) async fn end<'e>(
    db: impl PgExecutor<'e>,
    id: SessionId,
    end: SessionEnd,
) -> Result<Option<Session>, Error> {
    let row: Option<SessionRow> = sqlx::query_as(&format!(
        "update sessions.sessions set ended_at = greatest($2, started_at), end_reason = $3 \
         where id = $1 and ended_at is null returning {SESSION_COLUMNS}"
    ))
    .bind(id)
    .bind(end.at)
    .bind(end.reason.as_str())
    .fetch_optional(db)
    .await?;
    Ok(row.map(Session::try_from).transpose()?)
}

/// Writes the summary of a live row that is ending, in the transaction of its end (CMD-043).
/// An ended row keeps the summary it has.
pub(super) async fn save_summary(
    conn: &mut PgConnection,
    id: SessionId,
    summary: &QualityNumbers,
) -> Result<(), Error> {
    sqlx::query(
        "update sessions.sessions set quality_reports = $2, mean_hub_round_trip_ms = $3, \
                mean_gateway_round_trip_ms = $4, mean_processing_lag_ms = $5, \
                mean_frames_per_second = $6, mean_dropped_frames_per_second = $7, \
                mean_bytes_per_second = $8 \
         where id = $1 and ended_at is null",
    )
    .bind(id)
    .bind(i32::try_from(summary.reports).unwrap_or(i32::MAX))
    .bind(summary.hub_round_trip_ms)
    .bind(summary.gateway_round_trip_ms)
    .bind(summary.processing_lag_ms)
    .bind(summary.frames_per_second)
    .bind(summary.dropped_frames_per_second)
    .bind(summary.bytes_per_second)
    .execute(conn)
    .await?;
    Ok(())
}

pub(super) async fn get<'e>(
    db: impl PgExecutor<'e>,
    id: SessionId,
) -> Result<Option<Session>, Error> {
    let row: Option<SessionRow> = sqlx::query_as(&format!(
        "select {SESSION_COLUMNS} from sessions.sessions where id = $1"
    ))
    .bind(id)
    .fetch_optional(db)
    .await?;
    Ok(row.map(Session::try_from).transpose()?)
}

pub(super) struct Stale {
    pub(super) session: SessionId,
    pub(super) operator: Operator,
    pub(super) client: ClientAddr,
}

pub(super) async fn close_stale<'e>(
    db: impl PgExecutor<'e>,
    now: DateTime<Utc>,
) -> Result<Vec<Stale>, Error> {
    let rows: Vec<(SessionId, OperatorId, String, IpAddr)> = sqlx::query_as(
        "update sessions.sessions set ended_at = greatest($1, started_at), end_reason = $2 \
         where ended_at is null returning id, operator_id, operator_name, client_addr",
    )
    .bind(now)
    .bind(EndReason::HubShutdown.as_str())
    .fetch_all(db)
    .await?;
    let stale = rows
        .into_iter()
        .map(|(session, id, name, client)| Stale {
            session,
            // The hub ends a session a previous process left live (LOG-014 rule 1).
            operator: Operator {
                id,
                name,
                actor: Actor::hub(),
            },
            client: ClientAddr(client),
        })
        .collect();
    Ok(stale)
}
