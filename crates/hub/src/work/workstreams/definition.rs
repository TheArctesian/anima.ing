//! The check of what the person writes: a workstream, a piece and the reason of a decision
//! (WKS-001 to WKS-010, WKS-018, WKS-034). Pure. No refusal holds a value of the input, so no
//! error repeats a text of the person (LOG-007).

use std::{collections::HashSet, hash::Hash};

use uuid::Uuid;

use super::{
    Level,
    model::{Brief, Definition, Merge, Outline},
};
use crate::{
    api_errors::FieldError,
    text::{hides_nothing, is_plain},
    work::projects::MergeMethod,
};

const NAME_MAX: usize = 80;
const TITLE_MAX: usize = 120;
/// The most characters of one part of the brief, and of the description of a piece.
const TEXT_MAX: usize = 8000;
const FINISH_LINE_MAX: usize = 2000;
const REASON_MAX: usize = 2000;
const PROJECTS_MAX: usize = 20;
const MERGES_MAX: usize = 50;
const WAITS_MAX: usize = 50;
/// As GitHub: a longer name of a branch cannot go into a path.
const BRANCH_MAX_BYTES: usize = 255;

const NOT_AN_ID: &str = "Not a valid ID.";
const SECRET: &str = "This looks like a password, a key or a token. Take it out: the text goes to the vendor of the agent program.";

/// A workstream as a caller sent it, before the check.
#[derive(Clone, Debug)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "each is one switch of the K1 input"
)]
pub struct Draft {
    pub name: String,
    pub level: Level,
    pub brief: Brief,
    pub projects: Vec<String>,
    pub lead: Option<String>,
    pub merges: Vec<DraftMerge>,
    pub at_once: Option<i32>,
    pub review: bool,
    pub merges_own_checks: bool,
    pub reads_everyone: bool,
    /// The person saw the projects, the branches and what a merge starts there (WKS-020).
    pub confirmed: bool,
}

#[derive(Clone, Debug)]
pub struct DraftMerge {
    pub repository: String,
    pub branch: String,
    pub method: MergeMethod,
    pub own_procedure: bool,
}

/// A piece as a caller sent it.
#[derive(Clone, Debug)]
pub struct DraftPiece {
    pub title: String,
    pub description: String,
    pub finish_line: String,
    pub repository: Option<String>,
    pub waits_for: Vec<String>,
}

/// The refusals of one input, in the order of the fields.
#[derive(Default)]
pub(super) struct Refusals(Vec<FieldError>);

impl Refusals {
    pub(super) fn note(&mut self, field: &'static str, message: Option<&'static str>) {
        self.0
            .extend(message.map(|message| FieldError::new(field, message)));
    }

    /// The parsed ID, or a refusal of `field`.
    pub(super) fn id<T: From<Uuid>>(&mut self, field: &'static str, id: &str) -> Option<T> {
        let parsed = id.parse::<Uuid>().ok();
        self.note(field, parsed.is_none().then_some(NOT_AN_ID));
        parsed.map(T::from)
    }

    /// The parsed IDs, and a refusal of `field` when two of them are one, in any spelling.
    pub(super) fn ids<T: From<Uuid> + Copy + Eq + Hash>(
        &mut self,
        field: &'static str,
        ids: &[String],
        twice: &'static str,
    ) -> Vec<T> {
        let ids: Vec<T> = ids.iter().filter_map(|id| self.id(field, id)).collect();
        let each: HashSet<T> = ids.iter().copied().collect();
        self.note(field, (each.len() < ids.len()).then_some(twice));
        ids
    }

    pub(super) fn into_result<T>(self, value: T) -> Result<T, Vec<FieldError>> {
        if self.0.is_empty() {
            Ok(value)
        } else {
            Err(self.0)
        }
    }
}

/// The definition of a workstream, or each field that is not valid.
///
/// # Errors
/// One [`FieldError`] for each refusal, in the order of the fields.
pub fn check(draft: Draft) -> Result<Definition, Vec<FieldError>> {
    let mut refusals = Refusals::default();
    refusals.note("name", line_refusal(&draft.name, NAME_MAX));
    let brief = &draft.brief;
    for (field, text) in [
        ("brief.purpose", &brief.purpose),
        ("brief.notPartOfIt", &brief.not_part_of_it),
        ("brief.finishedWhen", &brief.finished_when),
        ("brief.openQuestions", &brief.open_questions),
    ] {
        refusals.note(field, text_refusal(text, TEXT_MAX));
    }
    let counted = (1..=PROJECTS_MAX).contains(&draft.projects.len());
    refusals.note(
        "projectIds",
        (!counted).then_some("Choose 1 to 20 projects."),
    );
    let twice = "Name each project one time.";
    let projects = refusals.ids("projectIds", &draft.projects, twice);
    let lead = (draft.lead.as_deref()).and_then(|id| refusals.id("leadBotId", id));
    let merges = merges(&mut refusals, draft.merges);
    refusals.note(
        "merges",
        (draft.level.hub_merges() && merges.is_empty())
            .then_some("Full auto needs one branch or more to merge into."),
    );
    refusals.note(
        "confirmed",
        (draft.level.hub_merges() && !draft.confirmed)
            .then_some("Confirm the projects, the branches and what a merge starts there."),
    );
    let at_once = (draft.at_once).unwrap_or(if draft.level.hub_merges() { 4 } else { 2 });
    refusals.note("atOnce", (at_once < 1).then_some("Use 1 or more."));
    refusals.into_result(Definition {
        name: draft.name,
        level: draft.level,
        brief: draft.brief,
        projects,
        lead,
        merges,
        at_once,
        review: draft.review,
        merges_own_checks: draft.merges_own_checks,
        reads_everyone: draft.reads_everyone,
    })
}

/// The outline of a piece, or each field that is not valid.
///
/// # Errors
/// One [`FieldError`] for each refusal, in the order of the fields.
pub fn check_piece(draft: DraftPiece) -> Result<Outline, Vec<FieldError>> {
    let mut refusals = Refusals::default();
    refusals.note("title", line_refusal(&draft.title, TITLE_MAX));
    refusals.note("description", text_refusal(&draft.description, TEXT_MAX));
    refusals.note(
        "finishLine",
        text_refusal(&draft.finish_line, FINISH_LINE_MAX),
    );
    let repository = (draft.repository.as_deref()).and_then(|id| refusals.id("repositoryId", id));
    let many = draft.waits_for.len() > WAITS_MAX;
    refusals.note("waitsFor", many.then_some("Name at most 50 pieces."));
    let twice = "Name each piece one time.";
    let waits_for = refusals.ids("waitsFor", &draft.waits_for, twice);
    refusals.into_result(Outline {
        title: draft.title,
        description: draft.description,
        finish_line: draft.finish_line,
        repository,
        waits_for,
    })
}

/// Why the reason of a decision is refused, if it is.
#[must_use]
pub fn reason_refusal(reason: &str) -> Option<&'static str> {
    text_refusal(reason, REASON_MAX)
}

fn merges(refusals: &mut Refusals, drafts: Vec<DraftMerge>) -> Vec<Merge> {
    let many = drafts.len() > MERGES_MAX;
    refusals.note("merges", many.then_some("Name at most 50 branches."));
    let mut merges: Vec<Merge> = Vec::new();
    for draft in drafts.into_iter().take(MERGES_MAX) {
        refusals.note("merges.branch", branch_refusal(&draft.branch));
        let Some(repository) = refusals.id("merges.repositoryId", &draft.repository) else {
            continue;
        };
        let twin = (merges.iter())
            .any(|merge| merge.repository == repository && merge.branch == draft.branch);
        refusals.note(
            "merges.branch",
            twin.then_some("Name each branch of a repository one time."),
        );
        merges.push(Merge {
            repository,
            branch: draft.branch,
            method: draft.method,
            own_procedure: draft.own_procedure,
        });
    }
    merges
}

/// Why the name of a branch is refused, if it is. An audit entry holds it, so it is no secret.
fn branch_refusal(name: &str) -> Option<&'static str> {
    if is_branch(name) {
        holds_secret(name).then_some(SECRET)
    } else {
        Some("Not a name that a branch can have.")
    }
}

/// Whether Git accepts the name for a branch (`git check-ref-format --branch`).
fn is_branch(name: &str) -> bool {
    let whole = !name.is_empty()
        && name.len() <= BRANCH_MAX_BYTES
        && is_plain(name)
        && !name.starts_with('-')
        && !name.ends_with('.')
        && name != "@";
    let no_part = ["..", "@{"].iter().all(|part| !name.contains(part));
    let no_mark = !name
        .chars()
        .any(|c| c.is_whitespace() || "~^:?*[\\".contains(c));
    let segments = name.split('/').all(|segment| {
        !segment.is_empty() && !segment.starts_with('.') && segment.strip_suffix(".lock").is_none()
    });
    whole && no_part && no_mark && segments
}

/// Why a text of one line is refused, if it is.
pub(super) fn line_refusal(text: &str, most: usize) -> Option<&'static str> {
    if text.trim().is_empty() {
        Some("Write one or more characters.")
    } else if text.chars().any(char::is_control) || !hides_nothing(text) {
        Some("Use one line, with no control or invisible character.")
    } else {
        text_refusal(text, most)
    }
}

/// Why a text of many lines is refused, if it is.
pub(super) fn text_refusal(text: &str, most: usize) -> Option<&'static str> {
    let plain = (text.chars()).all(|c| !c.is_control() || matches!(c, '\n' | '\r' | '\t'));
    if text.chars().count() > most {
        Some("The text is too long.")
    } else if !plain {
        Some("Use no control character other than a line end or a tab.")
    } else if !hides_nothing(text) {
        Some("Use no character that is invisible or that changes the direction of the text.")
    } else {
        holds_secret(text).then_some(SECRET)
    }
}

/// Whether the redaction of the hub would take something out of `text` (RED-001). It prefers to
/// find too much.
fn holds_secret(text: &str) -> bool {
    redaction::redact_document(text) != text
}
