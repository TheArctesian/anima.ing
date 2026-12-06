use std::fmt::Write as _;

use agent_threads::git::{ChangedFile, Changes, GitOutcome, PrePush, RemoteCheck, Status};

use crate::failure::Failure;
use crate::output::{
    Cell, Output, Table,
    text::{clean, enum_name},
};

pub(super) fn show(result: &GitOutcome, output: Output) -> Result<(), Failure> {
    if output.json() {
        let value = serde_json::to_value(result).map_err(|error| Failure::Write {
            reason: error.to_string(),
        })?;
        return output.raw(&value);
    }
    match result {
        GitOutcome::Status(status) => show_status(status, output),
        GitOutcome::RemoteChecked(check) => show_remote(check, output),
        GitOutcome::Checkpoints { checkpoints } => output.data(checkpoints, |rows| {
            let mut table = Table::new(vec!["TURN", "COMMIT", "UNIX TIME"]);
            for checkpoint in rows {
                table.row(vec![
                    Cell::new(&checkpoint.turn.to_string()),
                    Cell::new(&checkpoint.commit),
                    Cell::new(&checkpoint.at.to_string()),
                ]);
            }
            table
        }),
        GitOutcome::Changes(changes) => show_changes(changes, output),
        GitOutcome::Reverted { turn, undo } => {
            output.line(&format!("Restored turn {turn}. Undo: {}", clean(undo)))
        }
        restore @ (GitOutcome::RestorePreview { .. }
        | GitOutcome::FilesRestored { .. }
        | GitOutcome::RestoreUndone) => show_restore(restore, output),
        GitOutcome::Committed { commit, branch } => {
            let branch = branch
                .as_deref()
                .map_or_else(String::new, |branch| format!(" on {}", clean(branch)));
            output.line(&format!("Committed {}{branch}", clean(commit)))
        }
        push @ (GitOutcome::Pushed { .. } | GitOutcome::PushPreview { .. }) => {
            show_push(push, output)
        }
        GitOutcome::PullRequest(page) => output.line(&clean(&page.url)),
        GitOutcome::RecordedPullRequest { context } => show_link(context.as_deref(), output),
        GitOutcome::Removed {
            kept,
            recovery,
            original,
        } => show_removed(
            (kept.as_deref(), recovery.as_deref(), original.as_deref()),
            output,
        ),
        GitOutcome::Trusted => output.line("Git settings accepted."),
        GitOutcome::Refused { why } => Err(super::refused(why.clone())),
    }
}

fn show_link(
    context: Option<&agent_threads::git::pull_request::Context>,
    output: Output,
) -> Result<(), Failure> {
    let Some(context) = context else {
        return output.line("No linked pull request.");
    };
    let Some(link) = &context.linked else {
        return output.line("No linked pull request for the current branch.");
    };
    output.line(&format!(
        "Pull request #{} of {} on {} at {}",
        link.number,
        clean(&context.head.repository),
        clean(&context.head.branch),
        clean(&context.head.commit)
    ))
}

fn show_push(result: &GitOutcome, output: Output) -> Result<(), Failure> {
    match result {
        GitOutcome::Pushed {
            remote,
            branch,
            url,
            up_to_date,
            pre_push,
        } => {
            let verb = if *up_to_date { "Up to date" } else { "Pushed" };
            output.line(&format!(
                "{verb}: {} at {} ({})",
                clean(branch),
                clean(remote),
                visible_text(url)
            ))?;
            match pre_push {
                Some(PrePush::Passed) => output.line("The pre-push hook passed."),
                Some(PrePush::NoHook) => output.line("No executable pre-push hook was found."),
                Some(PrePush::Skipped) => {
                    output.line("Pre-push hooks were skipped for this thread.")
                }
                None => Ok(()),
            }
        }
        GitOutcome::PushPreview {
            review,
            remote,
            url,
            branch,
            commit,
        } => output.line(&format!(
            "Push {} on {} to {} ({})\nReview: {review}",
            clean(commit),
            clean(branch),
            clean(remote),
            visible_text(url)
        )),
        _ => Ok(()),
    }
}

fn show_restore(result: &GitOutcome, output: Output) -> Result<(), Failure> {
    match result {
        GitOutcome::RestorePreview {
            turn,
            checkpoint,
            preview,
            changes,
        } => {
            show_changes(changes, output)?;
            if let Some(preview) = preview {
                output.line(&format!(
                    "Turn {turn}; checkpoint {}; preview {}",
                    clean(checkpoint),
                    clean(preview)
                ))
            } else {
                output.line("No complete textual restore preview is available.")
            }
        }
        GitOutcome::FilesRestored { receipt } => {
            output.line(&format!("Files restored. Undo receipt: {}", clean(receipt)))
        }
        GitOutcome::RestoreUndone => output.line("The file restore was undone."),
        _ => unreachable!("the caller selects a restore result"),
    }
}

fn show_removed(
    (kept, recovery, original): (
        Option<&str>,
        Option<&std::path::Path>,
        Option<&std::path::Path>,
    ),
    output: Output,
) -> Result<(), Failure> {
    let kept = kept.map_or_else(String::new, |reference| {
        format!(" Git snapshot: {}.", clean(reference))
    });
    if let Some(recovery) = recovery {
        let recovery = recovery.display().to_string();
        output.line(&format!(
            "Worktree retired.{kept} Complete directory: {}",
            recovery.escape_debug()
        ))?;
        if let Some(original) = original {
            output.line(&format!(
                "Original directory: {}. Resolve relative nested Git links from their original locations. Use --git-dir and --work-tree to inspect recovered submodules.",
                original.display().to_string().escape_debug()
            ))?;
        }
        Ok(())
    } else if let Some(original) = original {
        output.line(&format!(
            "Cleared the worktree registration. Former path: {}. No worktree was found at the recorded recovery path.{kept} An existing branch stays in the repository.",
            original.display().to_string().escape_debug()
        ))
    } else {
        output.line(&format!("Worktree removed.{kept}"))
    }
}

fn show_status(status: &Status, output: Output) -> Result<(), Failure> {
    let branch = status.branch.as_deref().unwrap_or("(detached HEAD)");
    let upstream = status.upstream.as_deref().unwrap_or("(none)");
    output.line(&format!(
        "Branch: {}\nUpstream: {}\nAhead: {}  Behind: {}  Ahead of default: {}",
        clean(branch),
        clean(upstream),
        status.ahead,
        status.behind,
        status.ahead_of_default
    ))?;
    if let Some(url) = &status.push_url {
        output.line(&format!("Push URL: {}", visible_text(url)))?;
    }
    if let Some(check) = &status.remote_check {
        show_remote(check, output)?;
    }
    show_files(&status.files, output)?;
    if !status.changed.is_empty() {
        output.line("Review these Git settings before accepting them:")?;
        for line in &status.changed {
            output.line(&format!("  {}", visible_text(line)))?;
        }
        output.line(&format!("Acceptance digest: {}", clean(&status.accept)))?;
    }
    Ok(())
}

fn show_remote(check: &RemoteCheck, output: Output) -> Result<(), Failure> {
    let found = match (&check.commit, check.failed, check.from_anima) {
        (Some(commit), _, true) => format!("Anima's push receipt: {}", clean(commit)),
        (Some(commit), false, false) => format!("Remote commit: {}", clean(commit)),
        (_, true, _) => "Could not check the remote.".to_owned(),
        (None, false, _) => "Branch does not exist on the remote.".to_owned(),
    };
    let freshness = if check.from_anima && !check.failed {
        "Pushed"
    } else {
        "Checked"
    };
    output.line(&format!(
        "{} at {} ({})\n{found}\nLocal commit: {}\n{freshness} at Unix time: {}",
        clean(&check.branch),
        clean(&check.remote),
        visible_text(&check.url),
        clean(&check.local),
        check.asked_at
    ))
}

fn show_changes(changes: &Changes, output: Output) -> Result<(), Failure> {
    show_files(&changes.files, output)?;
    if changes.truncated {
        output.line("Patches could not be displayed in full.")?;
    }
    if changes.files.iter().any(|file| file.binary) {
        output.line("Binary changes require inspection outside this commit review.")?;
    }
    for patch in changes
        .files
        .iter()
        .filter_map(|file| file.patch.as_deref())
    {
        output.line(visible(patch.trim_end_matches('\n'), true).as_str())?;
    }
    if let Some(snapshot) = &changes.snapshot {
        output.line(&format!("Reviewed snapshot: {}", clean(snapshot)))?;
    }
    Ok(())
}

/// Keep Git's line structure. Escape non-ASCII and controls, including tabs, so invisible
/// characters and literal text that looks like an escape remain distinguishable.
pub(super) fn visible_text(text: &str) -> String {
    visible(text, false)
}

fn visible(patch: &str, multiline: bool) -> String {
    let mut visible = String::with_capacity(patch.len());
    for character in patch.chars() {
        match character {
            '\\' => visible.push_str("\\\\"),
            '\n' if multiline => visible.push(character),
            ' '..='~' => visible.push(character),
            other => {
                let _ = write!(visible, "\\u{{{:x}}}", u32::from(other));
            }
        }
    }
    visible
}

fn show_files(files: &[ChangedFile], output: Output) -> Result<(), Failure> {
    if files.is_empty() {
        return output.line("No changed files.");
    }
    output.data(&files, |files| {
        let mut table = Table::new(vec!["CHANGE", "FILE", "+", "-"]);
        for file in *files {
            let path = file.old_path.as_ref().map_or_else(
                || file.path.clone(),
                |old| format!("{old} -> {}", file.path),
            );
            table.row(vec![
                Cell::new(&enum_name(&file.kind)),
                Cell::new(&path),
                Cell::new(&file.additions.to_string()),
                Cell::new(&file.deletions.to_string()),
            ]);
        }
        table
    })
}
