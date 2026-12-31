//! The schedule of a bot: `--at` with `--days`, or `--every-hours`, in a time zone (THR-265).

use serde_json::{Map, Value, json};

use super::choices::DayArg;

#[derive(Debug, Default, clap::Args)]
pub struct ScheduleFlags {
    /// A time of day, HH:MM, with --days.
    #[arg(long, conflicts_with = "every_hours")]
    at: Option<String>,
    /// The days of --at, such as mon,fri (or repeat the flag).
    #[arg(long, value_enum, value_delimiter = ',')]
    days: Vec<DayArg>,
    /// An interval of 1 to 168 hours, in place of --at.
    #[arg(long)]
    every_hours: Option<i64>,
    /// The IANA time zone of the schedule, such as Europe/Berlin.
    #[arg(long)]
    time_zone: Option<String>,
    /// Take the schedule away.
    #[arg(long, conflicts_with_all = ["at", "days", "every_hours", "time_zone"])]
    no_schedule: bool,
}

impl ScheduleFlags {
    pub(super) fn is_empty(&self) -> bool {
        self.at.is_none()
            && self.days.is_empty()
            && self.every_hours.is_none()
            && self.time_zone.is_none()
            && !self.no_schedule
    }

    /// Lays the flags over the schedule of `base`.
    pub(super) fn lay(&self, base: &mut Map<String, Value>) {
        if self.no_schedule {
            base.insert("schedule".to_owned(), Value::Null);
            return;
        }
        let touched = self.at.is_some()
            || !self.days.is_empty()
            || self.every_hours.is_some()
            || self.time_zone.is_some();
        if !touched {
            return;
        }
        let mut schedule = match base.remove("schedule") {
            Some(Value::Object(schedule)) => schedule,
            _ => Map::new(),
        };
        if let Some(time) = &self.at {
            schedule.insert("time".to_owned(), json!(time));
            schedule.remove("everyHours");
        }
        if let Some(hours) = self.every_hours {
            schedule.insert("everyHours".to_owned(), json!(hours));
            schedule.remove("time");
            schedule.remove("days");
        }
        if !self.days.is_empty() {
            let days: Vec<&str> = self.days.iter().map(|day| day.k1()).collect();
            schedule.insert("days".to_owned(), json!(days));
        }
        if let Some(zone) = &self.time_zone {
            schedule.insert("timeZone".to_owned(), json!(zone));
        }
        base.insert("schedule".to_owned(), Value::Object(schedule));
    }
}
