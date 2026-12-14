//! The new activity of one repository that can start a bot of Code (THR-267, OD-THR129): the
//! comments, the opened issues and pull requests, the labels that were added and the failed
//! workflow runs. Each account is read with its numeric ID, which is the only thing that a gate
//! compares (THR-268); the login is data. Text from GitHub stays a plain `String`.

use chrono::{DateTime, SecondsFormat, Utc};
use serde::Deserialize;
use serde_json::Value;
use source_exchange::{Problem, Request, Response};

use super::{get, read, unreadable};

/// A GitHub account as an event names it. `id` is `None` for an account that is gone.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Account {
    pub id: Option<u64>,
    pub login: Option<String>,
}

#[derive(Deserialize)]
struct RawAccount {
    id: Option<u64>,
    login: Option<String>,
}

fn account(raw: Option<RawAccount>) -> Account {
    raw.map_or(
        Account {
            id: None,
            login: None,
        },
        |raw| Account {
            id: raw.id,
            login: raw.login,
        },
    )
}

/// What an issue number belongs to: GitHub numbers issues and pull requests in one row.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Thread {
    Issue(u64),
    Pull(u64),
}

/// A comment on an issue or on the conversation of a pull request.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Comment {
    pub id: u64,
    pub on: Thread,
    pub author: Account,
    pub body: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// An issue or a pull request with the text that opened it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Opened {
    pub id: u64,
    pub on: Thread,
    pub author: Account,
    pub body: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// A label that an account added to an issue or a pull request.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Labeled {
    pub id: u64,
    pub on: Thread,
    pub actor: Account,
    pub label: String,
    pub created_at: DateTime<Utc>,
}

/// One failed attempt of a workflow run.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FailedRun {
    pub id: u64,
    pub attempt: u32,
    /// The repository of the run and the repository of its head commit; a head in a different
    /// repository, or none, is a fork.
    pub repository: Option<u64>,
    pub head_repository: Option<u64>,
    /// The account that started this attempt: `triggering_actor`, else `actor`.
    pub started_by: Account,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// The repositories of the two sides of one pull request, for the gate of an opened pull request
/// (THR-294): a head in a different repository than the base, or a gone one, is a fork.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PullSides {
    pub number: u64,
    pub head_repository: Option<u64>,
    pub base_repository: Option<u64>,
}

fn stamp(at: DateTime<Utc>) -> String {
    at.to_rfc3339_opts(SecondsFormat::Secs, true)
}

/// `GET /repos/{o}/{r}/issues/comments`: each comment changed at or after `since`, the oldest
/// change first, one page of 100.
///
/// # Errors
/// A [`Problem`] when the repository name cannot go into a path.
pub fn comments_request(repository: &str, since: DateTime<Utc>) -> Result<Request, Problem> {
    let since = stamp(since);
    let filters = [
        ("sort", "updated"),
        ("direction", "asc"),
        ("since", since.as_str()),
    ];
    get(repository, "/issues/comments", &filters, Some(1))
}

/// `GET /repos/{o}/{r}/issues`: each issue and pull request changed at or after `since`, the
/// oldest change first, one page of 100.
///
/// # Errors
/// A [`Problem`] when the repository name cannot go into a path.
pub fn opened_request(repository: &str, since: DateTime<Utc>) -> Result<Request, Problem> {
    let since = stamp(since);
    let filters = [
        ("state", "all"),
        ("sort", "updated"),
        ("direction", "asc"),
        ("since", since.as_str()),
    ];
    get(repository, "/issues", &filters, Some(1))
}

/// `GET /repos/{o}/{r}/pulls`: the newest 100 pull requests by the time they were opened, in each
/// state.
///
/// # Errors
/// A [`Problem`] when the repository name cannot go into a path.
pub fn pulls_request(repository: &str) -> Result<Request, Problem> {
    let filters = [("state", "all"), ("sort", "created"), ("direction", "desc")];
    get(repository, "/pulls", &filters, Some(1))
}

/// `GET /repos/{o}/{r}/issues/events`: the newest 100 events of the issues and pull requests.
///
/// # Errors
/// A [`Problem`] when the repository name cannot go into a path.
pub fn labels_request(repository: &str) -> Result<Request, Problem> {
    get(repository, "/issues/events", &[], Some(1))
}

/// `GET /repos/{o}/{r}/actions/runs?status=failure`: the newest 100 failed runs.
///
/// # Errors
/// A [`Problem`] when the repository name cannot go into a path.
pub fn failed_runs_request(repository: &str) -> Result<Request, Problem> {
    get(
        repository,
        "/actions/runs",
        &[("status", "failure")],
        Some(1),
    )
}

/// The number at the end of `.../issues/<n>`.
fn number_of(issue_url: &str) -> Option<u64> {
    let last = issue_url.rsplit('/').next()?;
    let digits = !last.is_empty() && last.len() <= 19 && last.bytes().all(|b| b.is_ascii_digit());
    digits.then(|| last.parse().ok()).flatten()
}

/// A comment on a pull request has a page under `/pull/<n>`.
fn is_pull_page(html_url: &str) -> bool {
    html_url
        .split(['#', '?'])
        .next()
        .is_some_and(|page| page.split('/').any(|segment| segment == "pull"))
}

#[derive(Deserialize)]
struct RawComment {
    id: u64,
    user: Option<RawAccount>,
    body: Option<String>,
    issue_url: String,
    html_url: String,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

/// # Errors
/// A [`Problem`] when the status is not 200 or the body is not a list of comments.
pub fn comments_parse(response: &Response<'_>) -> Result<Vec<Comment>, Problem> {
    let raw: Vec<RawComment> = read(response, "comments")?;
    raw.into_iter()
        .map(|raw| {
            let number = number_of(&raw.issue_url).ok_or_else(|| unreadable("comments"))?;
            let on = if is_pull_page(&raw.html_url) {
                Thread::Pull(number)
            } else {
                Thread::Issue(number)
            };
            Ok(Comment {
                id: raw.id,
                on,
                author: account(raw.user),
                body: raw.body.unwrap_or_default(),
                created_at: raw.created_at,
                updated_at: raw.updated_at,
            })
        })
        .collect()
}

#[derive(Deserialize)]
struct RawOpened {
    id: u64,
    number: u64,
    user: Option<RawAccount>,
    body: Option<String>,
    pull_request: Option<Value>,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

/// # Errors
/// A [`Problem`] when the status is not 200 or the body is not a list of issues.
pub fn opened_parse(response: &Response<'_>) -> Result<Vec<Opened>, Problem> {
    let raw: Vec<RawOpened> = read(response, "issues")?;
    Ok(raw
        .into_iter()
        .map(|raw| Opened {
            id: raw.id,
            on: if raw.pull_request.is_some() {
                Thread::Pull(raw.number)
            } else {
                Thread::Issue(raw.number)
            },
            author: account(raw.user),
            body: raw.body.unwrap_or_default(),
            created_at: raw.created_at,
            updated_at: raw.updated_at,
        })
        .collect())
}

#[derive(Deserialize)]
struct RawLabel {
    name: Option<String>,
}

#[derive(Deserialize)]
struct RawIssue {
    number: u64,
    pull_request: Option<Value>,
}

#[derive(Deserialize)]
struct RawEvent {
    id: u64,
    event: String,
    actor: Option<RawAccount>,
    label: Option<RawLabel>,
    issue: Option<RawIssue>,
    created_at: DateTime<Utc>,
}

/// Only the `labeled` events with a label and an issue; each other event is left out.
///
/// # Errors
/// A [`Problem`] when the status is not 200 or the body is not a list of events.
pub fn labels_parse(response: &Response<'_>) -> Result<Vec<Labeled>, Problem> {
    let raw: Vec<RawEvent> = read(response, "issue events")?;
    Ok(raw
        .into_iter()
        .filter(|raw| raw.event == "labeled")
        .filter_map(|raw| {
            let issue = raw.issue?;
            let label = raw.label?.name?;
            let on = if issue.pull_request.is_some() {
                Thread::Pull(issue.number)
            } else {
                Thread::Issue(issue.number)
            };
            Some(Labeled {
                id: raw.id,
                on,
                actor: account(raw.actor),
                label,
                created_at: raw.created_at,
            })
        })
        .collect())
}

#[derive(Deserialize)]
struct RepositoryId {
    id: u64,
}

#[derive(Deserialize)]
struct RawRun {
    id: u64,
    run_attempt: Option<u32>,
    conclusion: Option<String>,
    repository: Option<RepositoryId>,
    head_repository: Option<RepositoryId>,
    actor: Option<RawAccount>,
    triggering_actor: Option<RawAccount>,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

#[derive(Deserialize)]
struct RunList {
    workflow_runs: Vec<RawRun>,
}

/// Only the runs whose conclusion is `failure`; the filter of the request is not trusted.
///
/// # Errors
/// A [`Problem`] when the status is not 200 or the body is not a list of runs.
pub fn failed_runs_parse(response: &Response<'_>) -> Result<Vec<FailedRun>, Problem> {
    let list: RunList = read(response, "workflow runs")?;
    Ok(list
        .workflow_runs
        .into_iter()
        .filter(|raw| raw.conclusion.as_deref() == Some("failure"))
        .map(|raw| FailedRun {
            id: raw.id,
            attempt: raw.run_attempt.unwrap_or(1),
            repository: raw.repository.map(|repository| repository.id),
            head_repository: raw.head_repository.map(|repository| repository.id),
            started_by: account(raw.triggering_actor.or(raw.actor)),
            created_at: raw.created_at,
            updated_at: raw.updated_at,
        })
        .collect())
}

#[derive(Deserialize)]
struct RawSide {
    repo: Option<RepositoryId>,
}

#[derive(Deserialize)]
struct RawPull {
    number: u64,
    head: RawSide,
    base: RawSide,
}

/// Only the number and the repository of each side: no text of GitHub.
///
/// # Errors
/// A [`Problem`] when the status is not 200 or the body is not a list of pull requests.
pub fn pulls_parse(response: &Response<'_>) -> Result<Vec<PullSides>, Problem> {
    let raw: Vec<RawPull> = read(response, "pull requests")?;
    Ok(raw
        .into_iter()
        .map(|raw| PullSides {
            number: raw.number,
            head_repository: raw.head.repo.map(|repository| repository.id),
            base_repository: raw.base.repo.map(|repository| repository.id),
        })
        .collect())
}
