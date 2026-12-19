//! `rollout.setting`: the one setting of the automatic rollouts (ROL-046, ROL-048) and the result
//! of the newest read of the release host.

use chrono::{DateTime, NaiveTime, Utc, Weekday};
use sqlx::{PgConnection, PgPool};

use super::super::{
    release::{Wanted, target_text},
    said::target_named,
    window::Window,
};

/// What the hub updates by itself (ROL-046). The default is `MachinesAndHub`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Automatically {
    Off,
    Machines,
    /// The machines, and the hub by the path of its kind (stage B of the plan, R-189).
    MachinesAndHub,
}

/// Why the newest read of the release host kept nothing new (`FetchError`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fault {
    Address,
    Unreachable,
    Status,
    Refused,
    Disk,
    Late,
}

const FAULTS: [(Fault, &str); 6] = [
    (Fault::Address, "address"),
    (Fault::Unreachable, "unreachable"),
    (Fault::Status, "status"),
    (Fault::Refused, "refused"),
    (Fault::Disk, "disk"),
    (Fault::Late, "late"),
];

const DAYS: [(Weekday, &str); 7] = [
    (Weekday::Mon, "mon"),
    (Weekday::Tue, "tue"),
    (Weekday::Wed, "wed"),
    (Weekday::Thu, "thu"),
    (Weekday::Fri, "fri"),
    (Weekday::Sat, "sat"),
    (Weekday::Sun, "sun"),
];

const AUTOMATIC: [(Automatically, &str); 3] = [
    (Automatically::Off, "off"),
    (Automatically::Machines, "machines"),
    (Automatically::MachinesAndHub, "machines_and_hub"),
];

fn text_of<T: PartialEq + Copy>(table: &[(T, &'static str)], value: T) -> &'static str {
    table
        .iter()
        .find(|(one, _)| *one == value)
        .map_or("", |(_, text)| text)
}

fn value_of<T: Copy>(table: &[(T, &'static str)], text: &str) -> Option<T> {
    table
        .iter()
        .find(|(_, one)| *one == text)
        .map(|(value, _)| *value)
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Setting {
    pub automatically: Automatically,
    /// `None`: an automatic step may start at each time.
    pub window: Option<Window>,
}

/// The newest read of the release host; `None` before the first.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HostRead {
    pub at: DateTime<Utc>,
    /// `None` when the read failed in no way.
    pub fault: Option<Fault>,
    /// Each release that a machine runs or keeps as its previous version and that the release
    /// host did not have (R-908 item 3).
    pub missing: Vec<Wanted>,
}

/// `<target>/<version>`, the folder of the release on the release host (ROL-005).
fn missing_text(wanted: &Wanted) -> String {
    format!("{}/{}", target_text(wanted.target), wanted.version)
}

fn missing_of(text: &str) -> Option<Wanted> {
    let (target, version) = text.split_once('/')?;
    Some(Wanted {
        version: version.parse().ok()?,
        target: target_named(target)?,
    })
}

type Row = (
    String,
    Option<Vec<String>>,
    Option<NaiveTime>,
    Option<i16>,
    Option<String>,
    Option<DateTime<Utc>>,
    Option<String>,
    Vec<String>,
);

fn window_of(
    days: Option<Vec<String>>,
    start: Option<NaiveTime>,
    hours: Option<i16>,
    time_zone: Option<String>,
) -> Option<Window> {
    Some(Window {
        days: days?
            .iter()
            .filter_map(|day| value_of(&DAYS, day))
            .collect(),
        start: start?,
        hours: u8::try_from(hours?).ok()?,
        time_zone: time_zone?.parse().ok()?,
    })
}

/// The setting and the newest read of the release host.
///
/// # Errors
///
/// The database failed.
pub async fn read(db: &PgPool) -> Result<(Setting, Option<HostRead>), sqlx::Error> {
    let (automatic, days, start, hours, time_zone, read_at, fault, missing): Row = sqlx::query_as(
        "SELECT automatic, window_days, window_start, window_hours, window_time_zone, read_at, \
             read_fault, read_missing FROM rollout.setting",
    )
    .fetch_one(db)
    .await?;
    let setting = Setting {
        automatically: value_of(&AUTOMATIC, &automatic).unwrap_or(Automatically::MachinesAndHub),
        window: window_of(days, start, hours, time_zone),
    };
    let host = read_at.map(|at| HostRead {
        at,
        fault: fault.as_deref().and_then(|text| value_of(&FAULTS, text)),
        missing: missing.iter().filter_map(|text| missing_of(text)).collect(),
    });
    Ok((setting, host))
}

/// Keeps `setting`, in the transaction of its audit entry (ROL-046, ROL-048).
///
/// # Errors
///
/// The database failed.
pub async fn write(conn: &mut PgConnection, setting: &Setting) -> Result<(), sqlx::Error> {
    let window = setting.window.as_ref();
    let days: Option<Vec<&str>> =
        window.map(|window| window.days.iter().map(|day| text_of(&DAYS, *day)).collect());
    sqlx::query(
        "UPDATE rollout.setting SET automatic = $1, window_days = $2, window_start = $3, \
             window_hours = $4, window_time_zone = $5",
    )
    .bind(text_of(&AUTOMATIC, setting.automatically))
    .bind(days)
    .bind(window.map(|window| window.start))
    .bind(window.map(|window| i16::from(window.hours)))
    .bind(window.map(|window| window.time_zone.name()))
    .execute(conn)
    .await?;
    Ok(())
}

/// The most missing releases that `rollout.setting.read_missing` holds (its CHECK, migration 0940).
const MOST_MISSING: usize = 256;

/// Keeps the result of one read of the release host, with the first [`MOST_MISSING`] missing
/// releases in the order of the read.
///
/// # Errors
///
/// The database failed.
pub async fn write_read(db: &PgPool, read: HostRead) -> Result<(), sqlx::Error> {
    let missing: Vec<String> = read
        .missing
        .iter()
        .take(MOST_MISSING)
        .map(missing_text)
        .collect();
    sqlx::query("UPDATE rollout.setting SET read_at = $1, read_fault = $2, read_missing = $3")
        .bind(read.at)
        .bind(read.fault.map(|fault| text_of(&FAULTS, fault)))
        .bind(missing)
        .execute(db)
        .await?;
    Ok(())
}
