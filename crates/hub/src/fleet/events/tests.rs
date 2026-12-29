use std::net::{IpAddr, Ipv4Addr};

use chrono::{DateTime, TimeZone, Utc};
use serde_json::Value;
use sqlx::{PgConnection, PgPool, Row};
use tokio::sync::broadcast::error::TryRecvError;
use uuid::Uuid;

use super::{
    AuditAction, AuditTarget, Bus, ClientAddr, EventSummary, NewAudit, NewEvent, Operator,
    Severity, Signal, Source, record,
};
use crate::ids::{DeviceId, EventId};

mod chain;
mod partition_grants;
mod partitions;
mod privileges;
mod redaction;
mod retention;
mod runtime_group;
mod runtime_role;
mod source;
mod text;
mod upkeep;

const DEVICE: &str = "0192f5a0-7c3e-7a52-9d1b-3f4e5a6b7c8d";
const OPERATOR: &str = "0192f5a0-7c3e-7a52-9d1b-000000000001";

/// A one-connection pool on the test database: the test superuser logs in, and its session
/// runs as `role` (like `SET ROLE`).
async fn pool_as(pool: &PgPool, role: &str) -> PgPool {
    connect((*pool.connect_options()).clone().options([("role", role)])).await
}

/// A one-connection pool on the test database that logs in as the LOGIN role `login`. The
/// login gets a throwaway password so TLS/SCRAM test servers work too (R-009).
async fn login_pool(pool: &PgPool, login: &str) -> PgPool {
    let password = Uuid::now_v7().simple().to_string();
    sqlx::query(&format!("alter role {login} password '{password}'"))
        .execute(pool)
        .await
        .unwrap();
    connect(
        (*pool.connect_options())
            .clone()
            .username(login)
            .password(&password),
    )
    .await
}

async fn connect(options: sqlx::postgres::PgConnectOptions) -> PgPool {
    sqlx::postgres::PgPoolOptions::new()
        .max_connections(1)
        .connect_with(options)
        .await
        .unwrap()
}

/// A cluster-wide role name no other test uses.
fn test_role(purpose: &str) -> String {
    format!("anima_test_{}_{purpose}", Uuid::now_v7().simple())
}

fn day(year: i32, month: u32, date: u32) -> DateTime<Utc> {
    Utc.with_ymd_and_hms(year, month, date, 12, 30, 0).unwrap()
}

fn device_event(message: &str) -> NewEvent {
    NewEvent {
        severity: Severity::Warning,
        source: Source::Check,
        device: Some((DEVICE.parse().unwrap(), "lab-router".to_owned())),
        message: message.to_owned(),
        actor: crate::fleet::events::ActorKind::Hub,
    }
}

fn new_audit(change: Value) -> NewAudit {
    NewAudit {
        operator: Operator {
            id: OPERATOR.parse().unwrap(),
            name: "operator".to_owned(),
            actor: crate::fleet::events::Actor::for_tests(),
        },
        action: AuditAction::Update,
        target: AuditTarget::Device(DEVICE.parse().unwrap()),
        client: ClientAddr(IpAddr::V4(Ipv4Addr::new(100, 64, 0, 7))),
        change,
    }
}

const SEVERITIES: [(Severity, &str); 3] = [
    (Severity::Info, "info"),
    (Severity::Warning, "warning"),
    (Severity::Error, "error"),
];

const SOURCES: [(Source, &str); 8] = [
    (Source::Check, "check"),
    (Source::Session, "session"),
    (Source::Device, "device"),
    (Source::Access, "access"),
    (Source::Hub, "hub"),
    (Source::Metrics, "metrics"),
    (Source::Notifications, "notification"),
    (Source::Vpn, "vpn"),
];

/// The value whose contract text is `text`; panics on text the contract does not list.
fn from_stored<T: Copy>(table: &[(T, &str)], text: &str) -> T {
    table
        .iter()
        .find(|(_, stored)| *stored == text)
        .map_or_else(
            || panic!("unexpected stored text {text:?}"),
            |(value, _)| *value,
        )
}

async fn stored_event(conn: &mut PgConnection, id: EventId) -> EventSummary {
    let row = sqlx::query(
        "select at, severity, source, device_id, device_name, message \
         from events.event_log where id = $1",
    )
    .bind(id)
    .fetch_one(conn)
    .await
    .unwrap();
    let device_id: Option<DeviceId> = row.get("device_id");
    let device_name: Option<String> = row.get("device_name");
    EventSummary {
        id,
        at: row.get("at"),
        severity: from_stored(&SEVERITIES, row.get("severity")),
        source: from_stored(&SOURCES, row.get("source")),
        device: device_id.zip(device_name),
        message: row.get("message"),
        actor: Some(crate::fleet::events::ActorKind::Hub),
    }
}

async fn partition_of(conn: &mut PgConnection, id: EventId) -> String {
    sqlx::query_scalar("select tableoid::regclass::text from events.event_log where id = $1")
        .bind(id)
        .fetch_one(conn)
        .await
        .unwrap()
}

#[sqlx::test(migrator = "crate::MIGRATIONS")]
async fn log_010_record_publishes_exactly_the_stored_event(pool: PgPool) {
    let mut conn = pool.acquire().await.unwrap();
    let bus = Bus::new(4);
    let mut receiver = bus.subscribe();
    let at = Utc.timestamp_opt(1_773_489_600, 123_456_789).unwrap();

    let id = record(&mut conn, &bus, at, device_event("Ping lost"))
        .await
        .unwrap();

    let stored = stored_event(&mut conn, id).await;
    assert_eq!(receiver.try_recv().unwrap(), Signal::Event(stored));
    assert_eq!(receiver.try_recv(), Err(TryRecvError::Empty));
}

#[sqlx::test(migrator = "crate::MIGRATIONS")]
async fn log_004_every_severity_and_source_round_trips_through_its_stored_text(pool: PgPool) {
    let mut conn = pool.acquire().await.unwrap();
    let bus = Bus::new(1);
    for (severity, _) in SEVERITIES {
        for (source, _) in SOURCES {
            let event = NewEvent {
                severity,
                source,
                ..device_event("round trip")
            };

            let id = record(&mut conn, &bus, day(2026, 3, 14), event)
                .await
                .unwrap();

            let stored = stored_event(&mut conn, id).await;
            assert_eq!((stored.severity, stored.source), (severity, source));
        }
    }
}
