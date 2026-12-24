//! The commits of a branch or a sha, newest first (PRJ-033).

pub mod compare;

/// Read history pinned to a single revision during paging.
///
/// # Errors
/// Refuses an invalid repository or revision.
pub fn window_request(
    repository: &str,
    sha: &str,
    since: &str,
    page: u32,
) -> Result<Request, Problem> {
    get(
        repository,
        "/commits",
        &[("sha", ref_value(sha, SUBJECT)?), ("since", since)],
        Some(page),
    )
}

/// # Errors
/// Refuses any revision other than a full hexadecimal commit ID.
pub fn diff_request(repository: &str, sha: &str) -> Result<Request, Problem> {
    if sha.len() != 40 || !sha.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err(crate::problem::problem(
            "ref_unusable",
            SUBJECT,
            "Invalid commit",
        ));
    }
    get(
        repository,
        &format!("/commits/{sha}"),
        &[("per_page", "31")],
        None,
    )
}

#[derive(Deserialize)]
pub struct Diff {
    pub sha: String,
    pub files: Vec<FileChange>,
}

#[derive(Deserialize)]
pub struct FileChange {
    pub filename: String,
    pub status: String,
    pub additions: i32,
    pub deletions: i32,
    pub patch: Option<String>,
}

/// # Errors
/// A fixed problem for an unusable response.
pub fn diff_parse(response: &Response<'_>) -> Result<Diff, Problem> {
    read(response, SUBJECT)
}

use chrono::{DateTime, Utc};
use serde::Deserialize;
use source_exchange::{Problem, Request, Response};

use super::path::ref_value;
use super::{get, read};

const SUBJECT: &str = "commits";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Commit {
    pub sha: String,
    /// The first line of the message, whole.
    pub title: String,
    /// The whole message, title included.
    pub message: String,
    pub author_name: String,
    /// The GitHub account GitHub matched to the author, when it matched one.
    pub author_login: Option<String>,
    pub authored_at: DateTime<Utc>,
    /// The committer's date; the authored date when GitHub gives no committer.
    pub committed_at: DateTime<Utc>,
    pub url: String,
    pub parents: usize,
}

#[derive(Deserialize)]
struct Person {
    name: Option<String>,
    date: DateTime<Utc>,
}

#[derive(Deserialize)]
struct Detail {
    message: String,
    author: Person,
    committer: Option<Person>,
}

/// GitHub's account for a commit: absent when no account matches, sometimes an empty object.
#[derive(Deserialize)]
struct Account {
    login: Option<String>,
}

#[derive(Deserialize)]
struct Parent {}

#[derive(Deserialize)]
struct Raw {
    sha: String,
    html_url: String,
    commit: Detail,
    author: Option<Account>,
    parents: Vec<Parent>,
}

impl Raw {
    fn into_commit(self) -> Commit {
        let authored_at = self.commit.author.date;
        Commit {
            sha: self.sha,
            title: self
                .commit
                .message
                .lines()
                .next()
                .unwrap_or_default()
                .to_owned(),
            message: self.commit.message,
            author_name: self.commit.author.name.unwrap_or_default(),
            author_login: self.author.and_then(|account| account.login),
            authored_at,
            committed_at: self.commit.committer.map_or(authored_at, |c| c.date),
            url: self.html_url,
            parents: self.parents.len(),
        }
    }
}

/// Starts from `git_ref`, a branch name or a commit sha, or the default branch when `None`.
///
/// # Errors
/// A [`Problem`] when the repository name or the ref cannot go into a request.
pub fn list_request(
    repository: &str,
    git_ref: Option<&str>,
    page: u32,
) -> Result<Request, Problem> {
    let mut filters = Vec::new();
    if let Some(git_ref) = git_ref {
        filters.push(("sha", ref_value(git_ref, SUBJECT)?));
    }
    get(repository, "/commits", &filters, Some(page))
}

/// The newest commit of `branch` alone, one commit to a page; read it with [`list_parse`].
///
/// # Errors
/// A [`Problem`] when the repository name or the branch cannot go into a request.
pub fn head_request(repository: &str, branch: &str) -> Result<Request, Problem> {
    get(
        repository,
        "/commits",
        &[("sha", ref_value(branch, SUBJECT)?), ("per_page", "1")],
        None,
    )
}

/// # Errors
/// A [`Problem`] when the status is not 200 or the body is not a list of commits.
pub fn list_parse(response: &Response<'_>) -> Result<Vec<Commit>, Problem> {
    let raw: Vec<Raw> = read(response, SUBJECT)?;
    Ok(raw.into_iter().map(Raw::into_commit).collect())
}

/// How a later commit stands to an earlier one of the same repository (HOST-039).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ancestry {
    /// The later commit descends from the earlier one: the branch moved forward.
    Ahead,
    /// The two are the same commit.
    Identical,
    /// The later commit does not descend from the earlier one: the history was rewritten.
    Rewritten,
}

#[derive(Deserialize)]
struct Comparison {
    status: String,
}

fn is_commit(sha: &str) -> bool {
    sha.len() == 40
        && sha
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

/// `GET /repos/{o}/{r}/compare/{base}...{head}`, one commit to a page: only its status is read.
///
/// # Errors
/// A [`Problem`] when the repository name cannot go into a path, or a sha is not 40 lower-case
/// hexadecimal digits.
pub fn compare_request(repository: &str, base: &str, head: &str) -> Result<Request, Problem> {
    if !is_commit(base) || !is_commit(head) {
        return Err(crate::problem::problem(
            "request_unusable",
            SUBJECT,
            "a commit is 40 lower-case hexadecimal digits",
        ));
    }
    get(
        repository,
        &format!("/compare/{base}...{head}"),
        &[("per_page", "1")],
        None,
    )
}

/// # Errors
/// A [`Problem`] when the status is not 200 or the body has no comparison status.
pub fn compare_parse(response: &Response<'_>) -> Result<Ancestry, Problem> {
    let raw: Comparison = read(response, SUBJECT)?;
    Ok(match raw.status.as_str() {
        "ahead" => Ancestry::Ahead,
        "identical" => Ancestry::Identical,
        _ => Ancestry::Rewritten,
    })
}
