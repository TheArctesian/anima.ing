//! `anima agents mark-hub-thread`: settles or snoozes a thread of any device on the hub (TH61).
//! No MCP tool does it: an agent never hides a thread from the person.

use agent_threads::control::MOST_SNOOZE;
use chrono::{TimeDelta, Utc};
use clap::ValueEnum;
use graphql_client::GraphQLQuery;

use crate::{
    failure::Failure,
    hub::scalars::DateTime,
    invocation::Invocation,
    output::{Cell, Table},
};

#[derive(GraphQLQuery)]
#[graphql(
    schema_path = "schema.graphql",
    query_path = "src/agents/hub_threads.graphql",
    response_derives = "Serialize"
)]
struct MarkHubThread;

use mark_hub_thread::AgentThreadMarkKind as Kind;

#[derive(Clone, Copy, Debug, PartialEq, Eq, ValueEnum)]
enum Mark {
    /// Move the thread to the shelf Settled.
    Settle,
    /// Take a settled thread back.
    Unsettle,
    /// Hide the thread until the time of `--for`.
    Snooze,
    /// End a snooze now.
    Wake,
}

#[derive(Debug, clap::Args)]
pub struct MarkArgs {
    /// The ID of the thread on the hub.
    thread: String,
    mark: Mark,
    /// The length of a snooze: `90m`, `3h` or `2d`, at most 30 days.
    #[arg(long = "for", value_parser = snooze_for, required_if_eq("mark", "snooze"))]
    length: Option<TimeDelta>,
}

impl MarkArgs {
    pub async fn run(self, invocation: &Invocation) -> Result<(), Failure> {
        let (kind, said) = match self.mark {
            Mark::Settle => (Kind::SETTLE, "settled"),
            Mark::Unsettle => (Kind::UNSETTLE, "active"),
            Mark::Snooze => (Kind::SNOOZE, "snoozed"),
            Mark::Wake => (Kind::WAKE, "active"),
        };
        let until: Option<DateTime> = self.length.map(|length| (Utc::now() + length).to_rfc3339());
        let marked = invocation
            .hub()?
            .run::<MarkHubThread>(mark_hub_thread::Variables {
                thread: self.thread,
                change: mark_hub_thread::AgentThreadMarkInput { kind, until },
            })
            .await?
            .mark_agent_thread;
        invocation.output.data(&marked, |marked| {
            let mut table = Table::new(vec!["ID", "TITLE", "SHELF"]);
            table.row(vec![
                Cell::new(&marked.id),
                Cell::new(&marked.title),
                Cell::new(said),
            ]);
            table
        })
    }
}

/// The length of a snooze from `90m`, `3h` or `2d`, at most 30 days.
pub(in crate::agents) fn snooze_for(text: &str) -> Result<TimeDelta, String> {
    let unit = text.chars().last().unwrap_or(' ');
    let number = &text[..text.len() - unit.len_utf8().min(text.len())];
    let count: i64 = number
        .parse()
        .ok()
        .filter(|count| *count > 0)
        .ok_or_else(|| format!("{text:?} is not a number and a unit, such as 3h"))?;
    let length = match unit {
        'm' => TimeDelta::try_minutes(count),
        'h' => TimeDelta::try_hours(count),
        'd' => TimeDelta::try_days(count),
        _ => return Err(format!("{text:?}: the unit is m, h or d")),
    };
    length
        .filter(|length| *length <= MOST_SNOOZE)
        .ok_or_else(|| format!("{text:?}: a snooze is at most 30 days"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn th61_a_snooze_length_is_a_number_and_a_unit() {
        assert_eq!(snooze_for("90m"), Ok(TimeDelta::minutes(90)));
        assert_eq!(snooze_for("3h"), Ok(TimeDelta::hours(3)));
        assert_eq!(snooze_for("2d"), Ok(TimeDelta::days(2)));
        assert_eq!(snooze_for("30d"), Ok(MOST_SNOOZE));
        for bad in [
            "",
            "h",
            "0h",
            "-1h",
            "3",
            "3w",
            "3 h",
            "31d",
            "99999999999999d",
            "3é",
        ] {
            assert!(snooze_for(bad).is_err(), "{bad:?}");
        }
    }
}
