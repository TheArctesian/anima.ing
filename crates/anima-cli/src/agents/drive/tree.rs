//! `anima agents tree`: the trees of the threads of this computer, the letters between the
//! threads of one tree, the end of the hold of a tree, the answer of the person at a soft limit
//! and the approval of the work of a child (TH80, TH82 to TH84; THR-066, THR-072, THR-110,
//! THR-114, THR-202). The letters are text of agents: they are shown to the person, never
//! followed.

use agent_threads::control::{Action, OVER_LIMIT, Outcome, ThreadRow};
use agent_threads::tree::{Forest, Letter};
use serde::Serialize;
use uuid::Uuid;

use super::{ThreadIdArgs, accepted, simple};
use crate::agents::runner::RunnerLink;
use crate::failure::Failure;
use crate::invocation::Invocation;
use crate::output::{Cell, Table, Tone};

/// The most characters of the text of a letter in one cell of the table.
const SHOWN_TEXT: usize = 80;

#[derive(Debug, clap::Subcommand)]
pub enum TreeCommand {
    /// Show the threads of this computer as trees: each child under the thread that started
    /// it, and why a tree waits for you.
    Show,
    /// List the letters between the threads of the tree of a thread, oldest first, with the
    /// state of each: queued, held, delivered, dropped or answered.
    Letters(ThreadIdArgs),
    /// Let the tree of a thread go on after its limit of letters or turns held it: its held
    /// letters wait again for their threads.
    Release(ThreadIdArgs),
    /// Answer yes at a soft limit of the tree of a thread: raise the limits one step (depth,
    /// children of one thread, threads at one time: 3, 5, 10, then 5, 10, 15, then double),
    /// and start the starts that waited. Asks first, or give --yes.
    Raise(ThreadIdArgs),
    /// Answer no at a soft limit of the tree of a thread: keep the limits, and drop the starts
    /// that waited.
    Keep(ThreadIdArgs),
    /// Approve the work of a child thread: the check "a person approved" of its next report
    /// passes.
    Approve(ThreadIdArgs),
}

/// One thread of a tree, as the command shows it.
#[derive(Debug, Serialize)]
struct Branch<'a> {
    depth: usize,
    #[serde(flatten)]
    row: &'a ThreadRow,
}

impl TreeCommand {
    /// Runs the command.
    ///
    /// # Errors
    /// [`Failure`] for a refusal of the runner, or a runner that is not there.
    pub async fn run(self, invocation: &Invocation) -> Result<(), Failure> {
        match self {
            Self::Show => show(invocation).await,
            Self::Letters(args) => letters(args.thread, invocation).await,
            Self::Release(args) => {
                let action = Action::ReleaseTree {
                    thread: args.thread,
                };
                simple(invocation, action, "The tree goes on.").await
            }
            Self::Raise(args) => {
                invocation.prompter.confirm(OVER_LIMIT)?;
                answer_limit(invocation, args.thread, true).await
            }
            Self::Keep(args) => answer_limit(invocation, args.thread, false).await,
            Self::Approve(args) => {
                let action = Action::ApproveDone {
                    thread: args.thread,
                };
                let said =
                    "You approved the work of this child: its next report can say done (checked).";
                simple(invocation, action, said).await
            }
        }
    }
}

/// The answer of the person at a soft limit of the tree of `thread` (THR-114).
async fn answer_limit(invocation: &Invocation, thread: Uuid, raise: bool) -> Result<(), Failure> {
    let mut link = RunnerLink::connect().await?;
    let answered = accepted(link.call(Action::AnswerLimit { thread, raise }).await?)?;
    if let Outcome::Limits { limits } = answered {
        let what = if raise {
            "The starts that waited go on"
        } else {
            "The limits stay and the starts that waited were dropped"
        };
        invocation.output.message(&format!(
            "{what}. The limits are {} deep, {} children of one thread and {} threads at one time.",
            limits.depth, limits.children, limits.running
        ));
    }
    Ok(())
}

async fn show(invocation: &Invocation) -> Result<(), Failure> {
    let mut link = RunnerLink::connect().await?;
    let Outcome::Threads { threads, .. } = accepted(link.call(Action::List).await?)? else {
        return Ok(());
    };
    let branches = branches(&threads);
    invocation
        .output
        .data(&branches, |branches| tree_table(branches))
}

/// The rows in the order of their trees: each root, then each thread below it, depth first.
fn branches(rows: &[ThreadRow]) -> Vec<Branch<'_>> {
    let forest = Forest::of(rows.iter().map(|row| (row.id, row.parent)));
    let row_of = |id: Uuid| rows.iter().find(|row| row.id == id);
    let mut shown = Vec::new();
    for root in rows.iter().filter(|row| forest.root(row.id) == row.id) {
        let mut stack = vec![(root.id, 0)];
        while let Some((id, depth)) = stack.pop() {
            let Some(row) = row_of(id) else { continue };
            shown.push(Branch { depth, row });
            let mut children = forest.children(id);
            children.reverse();
            stack.extend(children.into_iter().map(|child| (child, depth + 1)));
        }
    }
    shown
}

fn tree_table(branches: &[Branch<'_>]) -> Table {
    let mut table = Table::new(vec!["THREAD", "STATE", "PROGRAM", "TITLE", "WAITS"]);
    for branch in branches {
        let state = serde_json::to_value(branch.row.state).ok();
        let waits = branch.row.tree_held.as_deref().unwrap_or("");
        table.row(vec![
            Cell::new(&format!("{}{}", "  ".repeat(branch.depth), branch.row.id)),
            Cell::toned(
                state.as_ref().and_then(|v| v.as_str()).unwrap_or("-"),
                Tone::Muted,
            ),
            Cell::new(super::program_key(branch.row.program)),
            Cell::new(&branch.row.title),
            Cell::toned(waits, Tone::Warning),
        ]);
    }
    table
}

async fn letters(thread: Uuid, invocation: &Invocation) -> Result<(), Failure> {
    let mut link = RunnerLink::connect().await?;
    let Outcome::Letters { letters, held } =
        accepted(link.call(Action::Letters { thread }).await?)?
    else {
        return Ok(());
    };
    invocation
        .output
        .data(&letters, |letters| letter_table(letters))?;
    if let Some(held) = held {
        invocation.output.message(&format!(
            "This tree waits for you: {held} `anima agents tree release {thread}` lets it go on; at a soft limit, answer with `anima agents tree raise {thread}` or `anima agents tree keep {thread}`."
        ));
    }
    Ok(())
}

fn letter_table(letters: &[Letter]) -> Table {
    let mut table = Table::new(vec![
        "POSTED", "FROM", "TO", "KIND", "TURN", "STATE", "CHECKED", "TEXT",
    ]);
    for letter in letters {
        let kind = serde_json::to_value(letter.envelope.kind).ok();
        let state = serde_json::to_value(letter.state).ok();
        let word = |value: &Option<serde_json::Value>| {
            value
                .as_ref()
                .and_then(|value| value.as_str())
                .unwrap_or("-")
                .to_owned()
        };
        table.row(vec![
            Cell::new(&letter.posted.format("%Y-%m-%d %H:%M:%S").to_string()),
            Cell::new(&letter.envelope.from.to_string()),
            Cell::new(&letter.envelope.to.to_string()),
            Cell::new(&word(&kind)),
            Cell::new(&letter.envelope.turn.to_string()),
            Cell::toned(&word(&state), Tone::Muted),
            Cell::new(&shown_text(
                letter.envelope.checked.as_deref().unwrap_or("-"),
            )),
            Cell::new(&shown_text(&letter.envelope.text)),
        ]);
    }
    table
}

/// The first line of a text, at most [`SHOWN_TEXT`] characters.
fn shown_text(text: &str) -> String {
    let line = text.lines().next().unwrap_or_default();
    let mut shown: String = line.chars().take(SHOWN_TEXT).collect();
    if shown.len() < text.len() {
        shown.push_str("...");
    }
    shown
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(id: u128, parent: Option<u128>) -> ThreadRow {
        let mut row: ThreadRow = serde_json::from_value(serde_json::json!({
            "id": Uuid::from_u128(id), "program": "codex", "folder": "/w", "mode": "full_access",
            "state": "idle", "title": "", "started": "2026-12-12T00:00:00Z", "open": [],
        }))
        .expect("a row");
        row.parent = parent.map(Uuid::from_u128);
        row
    }

    #[test]
    fn th80_each_child_is_shown_under_its_parent_depth_first() {
        let rows = [
            row(1, None),
            row(3, Some(2)),
            row(2, Some(1)),
            row(4, None),
            row(5, Some(1)),
        ];
        let shown: Vec<(u128, usize)> = branches(&rows)
            .iter()
            .map(|branch| (branch.row.id.as_u128(), branch.depth))
            .collect();
        assert_eq!(shown, [(1, 0), (2, 1), (3, 2), (5, 1), (4, 0)]);
    }

    #[test]
    fn th82_a_long_letter_is_cut_to_one_line_in_the_table() {
        assert_eq!(shown_text("short"), "short");
        assert_eq!(shown_text("one\ntwo"), "one...");
        assert_eq!(shown_text(&"a".repeat(100)).len(), SHOWN_TEXT + 3);
    }
}
