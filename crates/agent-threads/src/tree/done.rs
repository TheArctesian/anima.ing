//! A "done" that the runner checks (THR-202): a brief can name the checks of "done", and the
//! report of the child says "done (checked)" only when each check passes; else it says "done
//! (claimed)" and names the checks that did not pass. No check runs a command that an agent
//! wrote: each check is one of a closed list, and each value in it is checked against a closed
//! alphabet before the runner reads anything with it.

use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::tools::BadCall;

/// The most checks that one brief names.
pub const MOST_CHECKS: usize = 8;

/// The most bytes of the text that a file must hold.
pub const MOST_HELD_TEXT: usize = 4_096;

/// The most bytes of a name of a branch or of a path in a check.
const MOST_NAME: usize = 200;

/// One check of "done" that a brief names.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "check", rename_all = "snake_case")]
pub enum DoneCheck {
    /// The checks of the pull request with this number pass.
    PullRequestChecks { pull_request: u64 },
    /// The branch `branch` is merged into the branch `into`.
    BranchMerged { branch: String, into: String },
    /// The commit of the worktree of the child is after the branch `base`.
    CommitAfterBase { base: String },
    /// The file at `path`, inside the folder of the child, holds `text`.
    FileHolds { path: String, text: String },
    /// The person approved the work of the child since its report before.
    PersonApproved,
}

/// What the runner found for one check.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Found {
    Passed,
    /// The check ran and did not pass; the words say why, in words of the runner.
    Failed(String),
    /// The runner could not check it here; the words say why.
    NotChecked(String),
}

impl DoneCheck {
    /// The checks of the argument `done` of a start; none when it is not there.
    ///
    /// # Errors
    /// [`BadCall::Field`] for a list that is too long, a check that is not known, or a value
    /// that is not of its alphabet.
    pub fn list_of(value: Option<&Value>) -> Result<Vec<Self>, BadCall> {
        let Some(value) = value else {
            return Ok(Vec::new());
        };
        let bad = || BadCall::Field("done");
        let items = value
            .as_array()
            .filter(|items| items.len() <= MOST_CHECKS)
            .ok_or_else(bad)?;
        items
            .iter()
            .map(|item| {
                let check: Self = serde_json::from_value(item.clone()).map_err(|_| bad())?;
                check.fits().then_some(check).ok_or_else(bad)
            })
            .collect()
    }

    /// Whether each value of the check is of its alphabet.
    #[must_use]
    pub fn fits(&self) -> bool {
        match self {
            Self::PullRequestChecks { pull_request } => *pull_request > 0,
            Self::BranchMerged { branch, into } => branch_ok(branch) && branch_ok(into),
            Self::CommitAfterBase { base } => branch_ok(base),
            Self::FileHolds { path, text } => {
                path_ok(path) && !text.is_empty() && text.len() <= MOST_HELD_TEXT
            }
            Self::PersonApproved => true,
        }
    }

    /// The check in words of the runner. Only values of a closed alphabet go into them, never
    /// the text that a file must hold, so the words can stand outside the fence of an
    /// envelope.
    #[must_use]
    pub fn words(&self) -> String {
        match self {
            Self::PullRequestChecks { pull_request } => {
                format!("the checks of pull request {pull_request} pass")
            }
            Self::BranchMerged { branch, into } => format!("{branch} is merged into {into}"),
            Self::CommitAfterBase { base } => format!("the commit is after {base}"),
            Self::FileHolds { path, .. } => format!("{path} holds the given text"),
            Self::PersonApproved => "a person approved".to_owned(),
        }
    }
}

/// The line of the runner about "done" for a report: `claimed` says whether the child said that
/// it is done; `found` holds each check of the brief with what the runner found.
#[must_use]
pub fn verdict(claimed: bool, found: &[(DoneCheck, Found)]) -> String {
    if !claimed {
        return "not done (the child did not say that it is done)".to_owned();
    }
    if found.is_empty() {
        return "done (claimed): the brief names no check of done".to_owned();
    }
    let open: Vec<String> = found
        .iter()
        .filter_map(|(check, found)| match found {
            Found::Passed => None,
            Found::Failed(why) => Some(format!("{}: failed, {why}", check.words())),
            Found::NotChecked(why) => Some(format!("{}: not checked, {why}", check.words())),
        })
        .collect();
    if open.is_empty() {
        let passed: Vec<String> = found.iter().map(|(check, _)| check.words()).collect();
        format!("done (checked): {}", passed.join("; "))
    } else {
        format!("done (claimed): {}", open.join("; "))
    }
}

/// A name of a branch that is safe as an argument and as a part of a ref: letters, digits and
/// `.`, `_`, `/`, `-`; not first `-` or `/`; no `..`, `//` or `@{`; not last `/`, `.` or `.lock`.
#[must_use]
pub fn branch_ok(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= MOST_NAME
        && name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '/' | '-'))
        && !name.starts_with(['-', '/', '.'])
        && !name.ends_with(['/', '.'])
        && !name.to_ascii_lowercase().ends_with(".lock")
        && !name.contains("..")
        && !name.contains("//")
        && !name.contains("/.")
}

/// A path inside the folder of the child: relative, of the alphabet of [`branch_ok`] and no
/// part `..`.
#[must_use]
pub fn path_ok(path: &str) -> bool {
    !path.is_empty()
        && path.len() <= MOST_NAME
        && path
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '/' | '-'))
        && !path.starts_with(['/', '-'])
        && path.split('/').all(|part| !part.is_empty() && part != "..")
}

#[cfg(test)]
mod tests {
    use super::{DoneCheck, Found, branch_ok, path_ok, verdict};
    use proptest::prelude::*;
    use serde_json::json;

    #[test]
    fn thr_202_a_brief_names_only_checks_of_the_closed_list_with_safe_values() {
        let checks = DoneCheck::list_of(Some(&json!([
            {"check": "pull_request_checks", "pull_request": 12},
            {"check": "branch_merged", "branch": "fix/a", "into": "main"},
            {"check": "commit_after_base", "base": "origin/main"},
            {"check": "file_holds", "path": "docs/a.md", "text": "hello"},
            {"check": "person_approved"},
        ])))
        .expect("five checks");
        assert_eq!(checks.len(), 5);
        for bad in [
            json!([{"check": "command", "run": "rm -rf /"}]),
            json!([{"check": "branch_merged", "branch": "--upload-pack=x", "into": "main"}]),
            json!([{"check": "commit_after_base", "base": "a..b"}]),
            json!([{"check": "file_holds", "path": "../../etc/passwd", "text": "root"}]),
            json!([{"check": "file_holds", "path": "/etc/passwd", "text": "root"}]),
            json!([{"check": "file_holds", "path": "a b", "text": "x"}]),
            json!([{"check": "pull_request_checks", "pull_request": 0}]),
            json!(std::iter::repeat_n(json!({"check": "person_approved"}), 9).collect::<Vec<_>>()),
            json!({"check": "person_approved"}),
        ] {
            assert!(DoneCheck::list_of(Some(&bad)).is_err(), "{bad}");
        }
        assert_eq!(DoneCheck::list_of(None), Ok(Vec::new()));
    }

    #[test]
    fn thr_202_done_is_checked_only_when_each_check_passes() {
        let merged = DoneCheck::BranchMerged {
            branch: "fix".into(),
            into: "main".into(),
        };
        let approved = DoneCheck::PersonApproved;
        let pull = DoneCheck::PullRequestChecks { pull_request: 3 };
        assert_eq!(
            verdict(
                true,
                &[
                    (merged.clone(), Found::Passed),
                    (approved.clone(), Found::Passed)
                ]
            ),
            "done (checked): fix is merged into main; a person approved"
        );
        let open = verdict(
            true,
            &[
                (merged, Found::Failed("it is not".into())),
                (approved, Found::Passed),
                (pull, Found::NotChecked("no forge here".into())),
            ],
        );
        assert_eq!(
            open,
            "done (claimed): fix is merged into main: failed, it is not; the checks of pull request 3 pass: not checked, no forge here"
        );
        assert!(verdict(true, &[]).starts_with("done (claimed)"));
        assert!(verdict(false, &[]).starts_with("not done"));
    }

    proptest! {
        #[test]
        fn thr_202_a_safe_name_has_no_newline_no_space_and_no_option(name in ".{0,64}") {
            if branch_ok(&name) || path_ok(&name) {
                prop_assert!(!name.starts_with('-'));
                prop_assert!(!name.contains(char::is_whitespace));
                prop_assert!(!name.chars().any(char::is_control));
                prop_assert!(!name.split('/').any(|part| part == ".."));
            }
        }
    }
}
