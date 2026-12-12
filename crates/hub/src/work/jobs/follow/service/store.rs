use chrono::{DateTime, Utc};
use serde_json::json;
use sqlx::PgConnection;
use uuid::Uuid;

use crate::{
    fleet::events::{
        self, AuditAction, AuditTarget, Bus, ClientAddr, Operator, Severity, Source, Trail,
        TrailEntry,
    },
    ids::{DeviceId, JobId, OperatorId, TokenId},
};

use super::super::{End, Owner, Receipt};

pub(super) const HUB_ADDRESS: ClientAddr =
    ClientAddr(std::net::IpAddr::V4(std::net::Ipv4Addr::LOCALHOST));

const COLUMNS: &str = "id, operator_id, requester_id, parent_id, device_id, container, tail, expires_at, claimed_at, reason";

#[derive(sqlx::FromRow)]
pub(super) struct Row {
    pub(super) id: Uuid,
    operator_id: OperatorId,
    requester_id: TokenId,
    parent_id: Option<TokenId>,
    pub(super) device_id: DeviceId,
    pub(super) container: String,
    pub(super) tail: i16,
    pub(super) expires_at: DateTime<Utc>,
    pub(super) claimed_at: Option<DateTime<Utc>>,
    reason: Option<String>,
}

impl Row {
    pub(super) fn owner(&self) -> Owner {
        Owner {
            operator: self.operator_id,
            token: self.requester_id,
            parent: self.parent_id,
        }
    }

    pub(super) fn receipt(&self) -> Receipt {
        Receipt {
            id: self.id,
            device: self.device_id,
            container: self.container.clone(),
            expires: self.expires_at,
        }
    }

    pub(super) fn reason(&self) -> Option<End> {
        self.reason.as_deref().map(End::parse)
    }
}

pub(super) enum Lookup {
    Request(Uuid),
    Follow(Uuid),
}

pub(super) async fn by_owner(
    conn: &mut PgConnection,
    (token, lookup): (TokenId, Lookup),
) -> Result<Option<Row>, sqlx::Error> {
    let (column, id) = match lookup {
        Lookup::Request(id) => ("request_id", id),
        Lookup::Follow(id) => ("id", id),
    };
    let sql = format!(
        "SELECT {COLUMNS} FROM jobs.container_follows WHERE requester_id = $1 AND {column} = $2"
    );
    sqlx::query_as(&sql)
        .bind(token)
        .bind(id)
        .fetch_optional(conn)
        .await
}

pub(super) async fn by_owner_locked(
    conn: &mut PgConnection,
    (token, id): (TokenId, Uuid),
) -> Result<Option<Row>, sqlx::Error> {
    let sql = format!(
        "SELECT {COLUMNS} FROM jobs.container_follows
         WHERE requester_id = $1 AND id = $2 FOR SHARE"
    );
    sqlx::query_as(&sql)
        .bind(token)
        .bind(id)
        .fetch_optional(conn)
        .await
}

pub(super) async fn insert(
    conn: &mut PgConnection,
    (receipt, tail, request): (&Receipt, i16, Uuid),
    owner: Owner,
    now: DateTime<Utc>,
) -> Result<Option<Row>, sqlx::Error> {
    let sql = format!(
        "INSERT INTO jobs.container_follows
           (id, operator_id, requester_id, parent_id, device_id, container, tail, request_id, created_at, expires_at)
         VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9,$10)
         ON CONFLICT (requester_id, request_id) DO NOTHING RETURNING {COLUMNS}"
    );
    sqlx::query_as(&sql)
        .bind(receipt.id)
        .bind(owner.operator)
        .bind(owner.token)
        .bind(owner.parent)
        .bind(receipt.device)
        .bind(&receipt.container)
        .bind(tail)
        .bind(request)
        .bind(now)
        .bind(receipt.expires)
        .fetch_optional(conn)
        .await
}

pub(super) async fn next(
    conn: &mut PgConnection,
    device: DeviceId,
    now: DateTime<Utc>,
) -> Result<Option<Row>, sqlx::Error> {
    let sql = format!(
        "SELECT {COLUMNS} FROM jobs.container_follows WHERE device_id = $1 AND claimed_at IS NULL
           AND ended_at IS NULL AND created_at + interval '15 seconds' > $2
         ORDER BY created_at, id LIMIT 1"
    );
    sqlx::query_as(&sql)
        .bind(device)
        .bind(now)
        .fetch_optional(conn)
        .await
}

pub(super) async fn held(
    conn: &mut PgConnection,
    device: DeviceId,
) -> Result<Vec<Row>, sqlx::Error> {
    let sql = format!(
        "SELECT {COLUMNS} FROM jobs.container_follows WHERE device_id = $1
          AND claimed_at IS NOT NULL AND ended_at IS NULL ORDER BY claimed_at, id LIMIT 16"
    );
    sqlx::query_as(&sql).bind(device).fetch_all(conn).await
}

pub(super) async fn by_holder(
    conn: &mut PgConnection,
    id: Uuid,
    device: DeviceId,
) -> Result<Option<Row>, sqlx::Error> {
    let sql =
        format!("SELECT {COLUMNS} FROM jobs.container_follows WHERE id = $1 AND device_id = $2");
    sqlx::query_as(&sql)
        .bind(id)
        .bind(device)
        .fetch_optional(conn)
        .await
}

pub(super) async fn claimed(
    conn: &mut PgConnection,
    id: Uuid,
    now: DateTime<Utc>,
) -> Result<bool, sqlx::Error> {
    let updated = sqlx::query(
        "UPDATE jobs.container_follows SET claimed_at = $2 WHERE id = $1 AND claimed_at IS NULL AND ended_at IS NULL",
    ).bind(id).bind(now).execute(conn).await?;
    Ok(updated.rows_affected() == 1)
}

pub(super) async fn end(
    conn: &mut PgConnection,
    id: Uuid,
    reason: End,
    now: DateTime<Utc>,
) -> Result<Option<Row>, sqlx::Error> {
    let sql = format!(
        "UPDATE jobs.container_follows SET ended_at = $2, reason = $3
          WHERE id = $1 AND ended_at IS NULL RETURNING {COLUMNS}"
    );
    sqlx::query_as(&sql)
        .bind(id)
        .bind(now)
        .bind(reason.word())
        .fetch_optional(conn)
        .await
}

pub(super) async fn audit(
    conn: &mut PgConnection,
    bus: &Bus,
    row: &Row,
    (actor, now): ((Operator, ClientAddr), DateTime<Utc>),
) -> Result<(), events::Error> {
    let reason = row.reason();
    Trail::new(bus, actor, now)
        .write(
            conn,
            TrailEntry {
                source: Source::Hub,
                severity: Severity::Info,
                device: None,
                message: if reason.is_some() {
                    "Container log follow ended."
                } else {
                    "Container log follow requested."
                }
                .to_owned(),
                action: if reason.is_some() {
                    AuditAction::Update
                } else {
                    AuditAction::Create
                },
                target: AuditTarget::Job(JobId::from(row.id)),
                change: json!({
                    "deviceId": row.device_id,
                    "containerId": row.container,
                    "at": now,
                    "outcome": reason.map_or("pending", End::word)
                }),
            },
        )
        .await
}
