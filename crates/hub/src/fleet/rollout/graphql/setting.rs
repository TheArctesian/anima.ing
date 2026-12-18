//! `setUpdateSetting` (ROL-046, ROL-048): "Update automatically" and its window.

use async_graphql::{Context, Result};
use chrono::NaiveTime;
use serde_json::json;

use super::{
    super::{
        store::{self, Setting},
        window::Window,
    },
    failed,
    read::setting_view,
    types::{UpdateAutomatically, UpdateSetting, UpdateWindowInput},
};
use crate::{
    api_errors::{FieldError, begin, commit, invalid},
    fleet::{
        access::person_only,
        events::{AuditAction, AuditTarget, Severity, Source, Trail, TrailEntry},
        maintenance::Weekday,
    },
};

const fn day_of(day: Weekday) -> chrono::Weekday {
    match day {
        Weekday::Mon => chrono::Weekday::Mon,
        Weekday::Tue => chrono::Weekday::Tue,
        Weekday::Wed => chrono::Weekday::Wed,
        Weekday::Thu => chrono::Weekday::Thu,
        Weekday::Fri => chrono::Weekday::Fri,
        Weekday::Sat => chrono::Weekday::Sat,
        Weekday::Sun => chrono::Weekday::Sun,
    }
}

/// The window of `input`, or each field that the operator must fix.
fn window_of(input: &UpdateWindowInput) -> Result<Window, Vec<FieldError>> {
    let mut problems = Vec::new();
    let mut days: Vec<chrono::Weekday> = input.days.iter().copied().map(day_of).collect();
    days.sort_by_key(chrono::Weekday::num_days_from_monday);
    days.dedup();
    if days.is_empty() {
        problems.push(FieldError::new("window.days", "Name at least one day."));
    }
    let start = NaiveTime::parse_from_str(&input.start, "%H:%M").ok();
    if start.is_none() {
        problems.push(FieldError::new("window.start", "Give the start as HH:MM."));
    }
    let hours = u8::try_from(input.hours)
        .ok()
        .filter(|hours| (1..=24).contains(hours));
    if hours.is_none() {
        problems.push(FieldError::new("window.hours", "Give 1 to 24 hours."));
    }
    let time_zone = input.time_zone.parse::<chrono_tz::Tz>().ok();
    if time_zone.is_none() {
        problems.push(FieldError::new(
            "window.timeZone",
            "Give an IANA time zone, such as Europe/Paris.",
        ));
    }
    match (start, hours, time_zone) {
        (Some(start), Some(hours), Some(time_zone)) if problems.is_empty() => Ok(Window {
            days,
            start,
            hours,
            time_zone,
        }),
        _ => Err(problems),
    }
}

pub(super) async fn set(
    ctx: &Context<'_>,
    automatically: UpdateAutomatically,
    window: Option<UpdateWindowInput>,
) -> Result<UpdateSetting> {
    person_only(ctx)?;
    let window = window
        .as_ref()
        .map(window_of)
        .transpose()
        .map_err(|problems| invalid(&problems))?;
    let setting = Setting {
        automatically: automatically.into(),
        window,
    };
    let view = setting_view(&setting);
    let trail = Trail::from_context(ctx)?;
    let mut tx = begin(ctx).await?;
    store::write(&mut tx, &setting).await.map_err(failed)?;
    let entry = TrailEntry {
        source: Source::Hub,
        severity: Severity::Info,
        device: None,
        message: "The setting \"Update automatically\" changed.".to_owned(),
        action: AuditAction::Update,
        target: AuditTarget::Setting("updates.automatic"),
        change: json!({
            "automatically": format!("{automatically:?}"),
            "window": view.window.as_ref().map(|window| json!({
                "days": window.days.iter().map(|day| format!("{day:?}")).collect::<Vec<_>>(),
                "start": window.start,
                "hours": window.hours,
                "timeZone": window.time_zone,
            })),
        }),
    };
    trail.write(&mut tx, entry).await.map_err(failed)?;
    commit(tx).await?;
    Ok(view)
}
