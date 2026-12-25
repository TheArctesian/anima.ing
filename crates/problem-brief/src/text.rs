//! The brief as text, for a person and for an agent.

use std::fmt::{self, Write as _};

use chrono::{DateTime, Utc};
use text_fence::{Mark, fenced};

use crate::brief::{Brief, CheckProblem};
use crate::history::Trend;
use crate::repeats::Repeated;

/// What the mark of the fence calls the text ([`Mark::new`]).
pub const SUBJECT: &str = "problem brief";

/// The brief as plain text.
#[must_use]
pub fn for_person(brief: &Brief) -> String {
    format!("{}\n\n{}", headline(brief), body(brief))
}

/// The brief for the prompt of an agent (PRB-010): the counts, which the hub made, then each text
/// in the fence of `mark`.
#[must_use]
pub fn for_agent(brief: &Brief, mark: &Mark) -> String {
    format!("{}\n{}", headline(brief), fenced(&body(brief), mark))
}

/// The counts and times only, with no text of others.
fn headline(brief: &Brief) -> String {
    let count = brief.problems.len() + usize::from(brief.silence.is_some());
    let problems = match count {
        0 => "No open problem on this device".to_owned(),
        1 => "1 open problem on this device".to_owned(),
        more => format!("{more} open problems on this device"),
    };
    let mut line = format!(
        "{problems}. {} of {} devices are Down. Made {}.",
        brief.devices_down,
        brief.devices_counted,
        time(brief.made_at)
    );
    if brief.many_down {
        line.insert_str(
            0,
            "More than half of the devices are Down: look at the network and the hub first. ",
        );
    }
    line
}

fn body(brief: &Brief) -> String {
    let mut text = String::new();
    // Writing to a `String` does not fail.
    let _ = write_body(&mut text, brief);
    text.trim_end().to_owned()
}

fn write_body(text: &mut String, brief: &Brief) -> fmt::Result {
    writeln!(
        text,
        "Device: {} ({}, {}), {}",
        brief.device,
        brief.kind,
        brief.os,
        brief.state.word()
    )?;
    if let Some(until) = brief.expected_offline_until {
        writeln!(
            text,
            "The device restarts and is expected back before {}.",
            time(until)
        )?;
    }
    problems(text, brief)?;
    if let Some(disk) = &brief.disk {
        let percent = amount(disk.percent, "%");
        writeln!(text, "\nFullest disk: {} is {percent} full now", disk.mount)?;
    }
    section(text, "Metrics, last 24 hours", &brief.metrics, metric)?;
    section(
        text,
        "Other devices with a problem",
        &brief.other_problems,
        |other| {
            let checks = other.checks.join(", ");
            let separator = if checks.is_empty() { "" } else { ": " };
            format!(
                "{} is {}{separator}{checks}",
                other.device,
                other.state.word()
            )
        },
    )?;
    section(
        text,
        "Devices that depend on this one",
        &brief.dependents,
        |dependent| format!("{} is {}", dependent.device, dependent.state.word()),
    )?;
    logs(text, brief)?;
    section(text, "Not in this brief", &brief.gaps, Clone::clone)
}

/// The changes and the events.
fn logs(text: &mut String, brief: &Brief) -> fmt::Result {
    section(text, "Changes, last 7 days", &brief.changes, |row| {
        let change = &row.entry;
        let separator = if change.detail.is_empty() { "" } else { ": " };
        format!(
            "{} {} {}{separator}{}{}",
            time(change.at),
            change.actor,
            change.action,
            change.detail,
            repeated(row)
        )
    })?;
    section(text, "Events, last 7 days", &brief.events, |row| {
        let event = &row.entry;
        format!(
            "{} {} {}{}",
            time(event.at),
            event.severity,
            event.message,
            repeated(row)
        )
    })
}

fn problems(text: &mut String, brief: &Brief) -> fmt::Result {
    writeln!(text, "\nProblems")?;
    if let Some(silence) = brief.silence {
        let since = silence
            .last_sent
            .map_or_else(String::new, |at| format!(" since {}", time(at)));
        writeln!(text, "- The daemon of the device sends nothing{since}.")?;
    } else if brief.problems.is_empty() {
        writeln!(text, "- None")?;
    }
    brief
        .problems
        .iter()
        .try_for_each(|problem| writeln!(text, "- {}", check(problem)))
}

fn check(problem: &CheckProblem) -> String {
    let since = problem.since.map_or_else(String::new, |since| {
        let earlier = if since.or_earlier { " or earlier" } else { "" };
        format!(" since {}{earlier}", time(since.at))
    });
    let message = problem
        .message
        .as_ref()
        .map_or_else(String::new, |message| format!(". Message: {message}"));
    let history = problem.last_24_hours;
    format!(
        "{} ({}) is {}{since}{message}. Last 24 hours: {} of {} heartbeats had a problem, and it \
         started {} times",
        problem.check,
        problem.kind,
        problem.state.word(),
        history.with_problem,
        history.heartbeats,
        history.times_started
    )
}

fn metric(trend: &Trend) -> String {
    let label = if trend.label.is_empty() {
        String::new()
    } else {
        format!(" {}", trend.label)
    };
    format!(
        "{}{label}: {} now, {} at the start, lowest {}, highest {} (last reading {})",
        trend.name,
        amount(trend.last, &trend.unit),
        amount(trend.first, &trend.unit),
        amount(trend.lowest, &trend.unit),
        amount(trend.highest, &trend.unit),
        time(trend.last_at)
    )
}

fn amount(value: f64, unit: &str) -> String {
    format!("{value:.1} {unit}").trim_end().to_owned()
}

fn section<T>(
    text: &mut String,
    title: &str,
    rows: &[T],
    line: impl Fn(&T) -> String,
) -> fmt::Result {
    writeln!(text, "\n{title}")?;
    if rows.is_empty() {
        return writeln!(text, "- None");
    }
    rows.iter()
        .try_for_each(|row| writeln!(text, "- {}", line(row)))
}

fn repeated<T>(row: &Repeated<T>) -> String {
    if row.times == 1 {
        return String::new();
    }
    format!(" ({} times since {})", row.times, time(row.first_at))
}

fn time(at: DateTime<Utc>) -> String {
    at.format("%Y-%m-%d %H:%M UTC").to_string()
}
