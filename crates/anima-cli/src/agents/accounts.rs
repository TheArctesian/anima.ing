//! `anima agents accounts` (THR-132) and `anima agents models` (TH104).
//! An account name is often the person's address, so no MCP tool gives it (THR-132).

use agent_threads::control::{AccountRow, Action, ListState, ModelRow, Outcome, ProgramState};
use agent_threads::drive::Limit;
use chrono::{DateTime, Utc};

use super::drive::{accepted, program_key};
use super::runner::RunnerLink;
use super::threads::shown::program_words;
use crate::failure::Failure;
use crate::invocation::Invocation;
use crate::output::{Cell, Output, Table, Tone};

/// # Errors
/// [`Failure`] when the runner is not there.
pub async fn accounts(invocation: &Invocation) -> Result<(), Failure> {
    let mut link = RunnerLink::connect().await?;
    let Outcome::Accounts { accounts } = accepted(link.call(Action::Accounts).await?)? else {
        return Ok(());
    };
    if accounts.is_empty() {
        invocation
            .output
            .message("No program of this computer said its account yet. Start a thread first.");
        return Ok(());
    }
    invocation.output.data(&accounts, |rows| table(rows))
}

/// # Errors
/// [`Failure`] when the runner is not there.
pub async fn models(invocation: &Invocation) -> Result<(), Failure> {
    let mut link = RunnerLink::connect().await?;
    let Outcome::Models { models, programs } = accepted(link.call(Action::Models).await?)? else {
        return Ok(());
    };
    let output = invocation.output;
    if !models.is_empty() {
        output.data(&models, |rows| model_table(rows))?;
    }
    let reported = !output.json() && show_model_statuses(output, &models, &programs);
    if models.is_empty() && !reported {
        output.message(
            "No agent program of this computer gave its models: none was found, or none answered.",
        );
    }
    Ok(())
}

fn show_model_statuses(output: Output, models: &[ModelRow], programs: &[ProgramState]) -> bool {
    let mut reported = false;
    for status in programs {
        if models
            .iter()
            .any(|row| row.program == status.program && !row.models.is_empty())
        {
            continue;
        }
        let words = match status.state {
            ListState::Listed => "The runner returned no models.",
            ListState::Asking => "Model discovery is still running.",
            ListState::Failed => "Model discovery failed. Retry after one minute.",
            ListState::Missing => "Program executable not found.",
            ListState::NotAsked => "The runner has not requested models yet.",
        };
        let program = program_words(program_key(status.program));
        output.message(&format!("{program}: {words}"));
        reported = true;
    }
    reported
}

fn model_table(rows: &[ModelRow]) -> Table {
    let mut table = Table::new(vec!["PROGRAM", "MODEL", "NAME", "EFFORTS", "SPEEDS"]);
    for row in rows {
        let program = program_words(program_key(row.program));
        for model in &row.models {
            let efforts = if model.efforts.is_empty() {
                "-".to_owned()
            } else {
                model.efforts.join(", ")
            };
            let speeds: Vec<&str> = model.speeds.iter().map(|speed| speed.id.as_str()).collect();
            let name = if model.legacy {
                format!("{} (older)", model.name)
            } else {
                model.name.clone()
            };
            table.row(vec![
                Cell::new(program),
                Cell::new(&model.value),
                Cell::new(&name),
                Cell::toned(&efforts, Tone::Muted),
                Cell::toned(&speeds.join(", "), Tone::Muted),
            ]);
        }
    }
    table
}

fn table(rows: &[AccountRow]) -> Table {
    let mut table = Table::new(vec!["PROGRAM", "ACCOUNT", "PLAN", "LIMITS", "REPORTED"]);
    for row in rows {
        let name = match &row.facts.name {
            _ if row.facts.signed_out => "Signed out",
            Some(name) => name.reveal(),
            None => "Account not known",
        };
        table.row(vec![
            Cell::new(program_words(program_key(row.program))),
            Cell::new(name),
            Cell::new(row.facts.plan.as_deref().unwrap_or("-")),
            Cell::new(&limits_text(&row.facts.limits)),
            Cell::toned(&row.at.format("%H:%M").to_string(), Tone::Muted),
        ]);
    }
    table
}

fn limits_text(limits: &[Limit]) -> String {
    if limits.is_empty() {
        return "-".to_owned();
    }
    limits
        .iter()
        .map(|limit| {
            let reset = limit
                .resets_at
                .and_then(|at| DateTime::<Utc>::from_timestamp(at, 0))
                .map_or_else(String::new, |at| {
                    format!(
                        " (resets {})",
                        at.with_timezone(&chrono::Local).format("%a %H:%M")
                    )
                });
            let reached = if limit.reached { ", reached" } else { "" };
            let used = limit
                .used_percent
                .map_or_else(String::new, |used| format!(" {used}%"));
            format!("{}{used}{reached}{reset}", limit.window)
        })
        .collect::<Vec<_>>()
        .join("; ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn thr_132_limits_read_as_words() {
        let limit = |window: &str, used: Option<u8>, reached| Limit {
            window: window.into(),
            used_percent: used,
            resets_at: None,
            reached,
        };
        assert_eq!(limits_text(&[]), "-");
        assert_eq!(
            limits_text(&[
                limit("300 min", Some(42), false),
                limit("seven_day", Some(100), true),
                limit("five_hour", None, true)
            ]),
            "300 min 42%; seven_day 100%, reached; five_hour, reached"
        );
    }
}
