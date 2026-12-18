//! `anima update set` (ROL-046, ROL-048).

use super::documents::{UpdateSettingSet, update_setting_set};
use crate::failure::Failure;
use crate::invocation::Invocation;
use crate::output::Table;
use crate::output::text::enum_name;

use update_setting_set::{UpdateAutomatically, UpdateWindowInput, Weekday};

/// What the hub updates by itself.
#[derive(Clone, Copy, Debug, PartialEq, Eq, clap::ValueEnum)]
pub enum Automatically {
    /// Nothing: each rollout starts with a press.
    Off,
    /// The machines.
    Machines,
    /// The machines, and the hub when its own update is built.
    MachinesAndHub,
}

/// A day of the window.
#[derive(Clone, Copy, Debug, PartialEq, Eq, clap::ValueEnum)]
pub enum Day {
    Mon,
    Tue,
    Wed,
    Thu,
    Fri,
    Sat,
    Sun,
}

#[derive(Debug, clap::Args)]
pub struct SetArgs {
    /// What the hub updates by itself.
    #[arg(long, value_enum)]
    automatically: Automatically,
    /// The days of the window, such as mon,tue; with --start, --hours and --time-zone. No window:
    /// an automatic step starts at any time.
    #[arg(long, value_enum, value_delimiter = ',', requires_all = ["start", "hours", "time_zone"])]
    days: Vec<Day>,
    /// The start of the window, HH:MM in its time zone.
    #[arg(long)]
    start: Option<String>,
    /// The length of the window, 1 to 24 hours.
    #[arg(long)]
    hours: Option<i64>,
    /// The time zone of the window, such as Europe/Paris.
    #[arg(long)]
    time_zone: Option<String>,
}

const fn weekday(day: Day) -> Weekday {
    match day {
        Day::Mon => Weekday::MON,
        Day::Tue => Weekday::TUE,
        Day::Wed => Weekday::WED,
        Day::Thu => Weekday::THU,
        Day::Fri => Weekday::FRI,
        Day::Sat => Weekday::SAT,
        Day::Sun => Weekday::SUN,
    }
}

impl SetArgs {
    /// Sets the setting and prints it.
    ///
    /// # Errors
    /// The hub's refusal: `VALIDATION` for a window that it cannot read.
    pub async fn run(self, invocation: &Invocation) -> Result<(), Failure> {
        let hub = invocation.hub()?;
        let automatically = match self.automatically {
            Automatically::Off => UpdateAutomatically::OFF,
            Automatically::Machines => UpdateAutomatically::MACHINES,
            Automatically::MachinesAndHub => UpdateAutomatically::MACHINES_AND_HUB,
        };
        let window = match (self.start, self.hours, self.time_zone) {
            (Some(start), Some(hours), Some(time_zone)) if !self.days.is_empty() => {
                Some(UpdateWindowInput {
                    days: self.days.into_iter().map(weekday).collect(),
                    start,
                    hours,
                    time_zone,
                })
            }
            _ => None,
        };
        let variables = update_setting_set::Variables {
            automatically,
            window,
        };
        let setting = hub
            .run::<UpdateSettingSet>(variables)
            .await?
            .set_update_setting;
        invocation.output.data(&setting, |setting| {
            let mut table = Table::record();
            table.pair(
                "Automatically",
                enum_name(&setting.automatically).to_lowercase().as_str(),
            );
            let window = setting.window.as_ref().map_or_else(
                || "any time".to_owned(),
                |window| {
                    format!(
                        "from {} for {} hours ({})",
                        window.start, window.hours, window.time_zone
                    )
                },
            );
            table.pair("Window", window.as_str());
            table
        })
    }
}
