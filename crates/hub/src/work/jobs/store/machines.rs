use chrono::{DateTime, Utc};
use daemon_core::wire::Switch;
use sqlx::{PgConnection, PgPool};

use super::{read_word, word};
use crate::{
    ids::DeviceId,
    work::jobs::{
        Error,
        model::{Fault, Machine},
    },
};

type MachineRow = (
    String,
    bool,
    bool,
    Option<DateTime<Utc>>,
    Option<DateTime<Utc>>,
    bool,
);

pub(in crate::work::jobs) async fn machine_locked(
    conn: &mut PgConnection,
    device: DeviceId,
) -> Result<Option<Machine>, Error> {
    let row: Option<MachineRow> = sqlx::query_as(
        "SELECT switch, unclean, off_by_operator, off_until, first_on_at, excluded \
         FROM jobs.machines \
         WHERE device_id = $1 FOR UPDATE",
    )
    .bind(device)
    .fetch_optional(conn)
    .await?;
    row.map(
        |(switch, unclean, off_by_operator, off_until, first_on_at, excluded)| {
            Ok(Machine {
                device,
                switch: read_word::<Switch>(&switch)?,
                unclean,
                off_by_operator,
                off_until,
                first_on_at,
                excluded,
            })
        },
    )
    .transpose()
}

type ListedRow = (
    DeviceId,
    String,
    bool,
    bool,
    Option<DateTime<Utc>>,
    Option<DateTime<Utc>>,
    bool,
);

pub(in crate::work::jobs) async fn machines(
    db: &sqlx::PgPool,
) -> Result<std::collections::HashMap<DeviceId, Machine>, Error> {
    let rows: Vec<ListedRow> = sqlx::query_as(
        "SELECT device_id, switch, unclean, off_by_operator, off_until, first_on_at, excluded \
             FROM jobs.machines",
    )
    .fetch_all(db)
    .await?;
    rows.into_iter()
        .map(
            |(device, switch, unclean, off_by_operator, off_until, first_on_at, excluded)| {
                let machine = Machine {
                    device,
                    switch: read_word::<Switch>(&switch)?,
                    unclean,
                    off_by_operator,
                    off_until,
                    first_on_at,
                    excluded,
                };
                Ok((device, machine))
            },
        )
        .collect()
}

pub(in crate::work::jobs) async fn save_machine(
    conn: &mut PgConnection,
    machine: &Machine,
    now: DateTime<Utc>,
) -> Result<(), Error> {
    sqlx::query(
        "INSERT INTO jobs.machines (device_id, switch, unclean, off_by_operator, off_until, \
         first_on_at, last_claim_at) VALUES ($1, $2, $3, $4, $5, $6, $7) \
         ON CONFLICT (device_id) DO UPDATE SET switch = $2, unclean = $3, off_by_operator = $4, \
         off_until = $5, first_on_at = $6, last_claim_at = $7",
    )
    .bind(machine.device)
    .bind(word(&machine.switch)?)
    .bind(machine.unclean)
    .bind(machine.off_by_operator)
    .bind(machine.off_until)
    .bind(machine.first_on_at)
    .bind(now)
    .execute(conn)
    .await?;
    Ok(())
}

pub(in crate::work::jobs) async fn add_fault(
    conn: &mut PgConnection,
    (device, fault): (DeviceId, Fault),
    at: DateTime<Utc>,
    since: DateTime<Utc>,
) -> Result<usize, Error> {
    let known: Option<(i64,)> = sqlx::query_as(
        "WITH added AS ( \
           INSERT INTO jobs.faults (device_id, at, kind) \
           SELECT $1, $2, $3 WHERE EXISTS (SELECT FROM devices.devices WHERE id = $1) \
           RETURNING 1 \
         ) SELECT (SELECT count(*) FROM added) + \
                  (SELECT count(*) FROM jobs.faults WHERE device_id = $1 AND at > $4)",
    )
    .bind(device)
    .bind(at)
    .bind(fault.as_str())
    .bind(since)
    .fetch_optional(conn)
    .await?;
    Ok(usize::try_from(known.map_or(0, |(faults,)| faults)).unwrap_or(usize::MAX))
}

pub(in crate::work::jobs) async fn set_off_until(
    conn: &mut PgConnection,
    device: DeviceId,
    until: DateTime<Utc>,
) -> Result<(), Error> {
    sqlx::query("UPDATE jobs.machines SET off_until = $2 WHERE device_id = $1")
        .bind(device)
        .bind(until)
        .execute(conn)
        .await?;
    Ok(())
}

pub(in crate::work::jobs) async fn set_device_work(
    conn: &mut PgConnection,
    device: DeviceId,
    on: bool,
    at: DateTime<Utc>,
) -> Result<(), Error> {
    sqlx::query(
        "INSERT INTO jobs.machines (device_id, switch, unclean, off_by_operator, last_claim_at)
         VALUES ($1, 'off', false, NOT $2, $3)
         ON CONFLICT (device_id) DO UPDATE SET off_by_operator = NOT $2",
    )
    .bind(device)
    .bind(on)
    .bind(at)
    .execute(conn)
    .await?;
    Ok(())
}

pub(in crate::work::jobs) async fn at_work(db: &PgPool, device: DeviceId) -> Result<bool, Error> {
    Ok(sqlx::query_scalar(
        "SELECT EXISTS (SELECT FROM jobs.jobs WHERE device_id = $1
         AND state IN ('claimed', 'preparing', 'running', 'finishing'))",
    )
    .bind(device)
    .fetch_one(db)
    .await?)
}
