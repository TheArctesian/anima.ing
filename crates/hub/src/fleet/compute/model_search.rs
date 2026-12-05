//! The search of Hugging Face for the Models page (R-NEW-modelbrowse; compute plan Section 4.1.1;
//! LIBM-004). The hub reads `/api/models` of `huggingface.co` through [`Source`], keeps each
//! answer 10 minutes in [`Memory`] and limits the searches. Each text of an answer is data
//! (MCP-008). Messages in [`Error`] hold no input value and no search text (LOG-007).

mod answer;
mod featured;
pub mod graphql;
mod memory;
mod source;
#[cfg(test)]
mod tests;

use std::sync::Mutex;

use chrono::{DateTime, Utc};
use sqlx::PgPool;

use super::library;
use crate::api_errors::FieldError;

pub use answer::{Found, Scope, Sort};
pub use featured::FEATURED;
pub use memory::Memory;
pub use source::{HuggingFaceSearch, Source, SourceError};

/// At most this many approved organisations are searched.
const MOST_ORGANISATIONS: usize = 8;
const LONGEST_TEXT: usize = 80;
/// The two organisations of the default list, which come first when they are approved.
const FIRST: [&str; 2] = ["unsloth", "mlx-community"];

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("input is not valid")]
    Validation(FieldError),
    #[error("the search of Hugging Face is not possible now: {0}")]
    Source(#[from] SourceError),
    #[error("the limit of searches is reached")]
    Limited,
    #[error("the library failed: {0}")]
    Library(#[from] library::Error),
}

/// What a caller asks.
#[derive(Clone, Debug)]
pub struct Request {
    pub text: String,
    pub scope: Scope,
    pub sort: Sort,
    pub first: usize,
}

/// The answer: the repositories with their flags of this request.
#[derive(Clone, Debug)]
pub struct Search {
    pub repositories: Vec<Listed>,
    pub read_at: DateTime<Utc>,
    pub organisations_left_out: usize,
}

/// A found repository with the flags that the hub sets at each request.
#[derive(Clone, Debug)]
pub struct Listed {
    pub found: Found,
    pub approved: bool,
    pub featured: bool,
}

/// The trimmed text, or the refusal on `text`.
fn checked_text(text: &str) -> Result<String, Error> {
    let text = text.trim();
    if text.chars().count() > LONGEST_TEXT || text.chars().any(char::is_control) {
        return Err(Error::Validation(FieldError::new(
            "text",
            "Use at most 80 characters, with no control character.",
        )));
    }
    Ok(text.to_owned())
}

/// The approved organisations that a search reads, in order, and the count left out.
#[must_use]
pub fn searched(approved: &[String]) -> (Vec<String>, usize) {
    let mut ordered: Vec<String> = FIRST
        .iter()
        .filter_map(|first| {
            approved
                .iter()
                .find(|each| each.eq_ignore_ascii_case(first))
        })
        .cloned()
        .collect();
    let mut rest: Vec<&String> = approved
        .iter()
        .filter(|each| !FIRST.iter().any(|first| each.eq_ignore_ascii_case(first)))
        .collect();
    rest.sort_by_key(|each| each.to_lowercase());
    ordered.extend(rest.into_iter().cloned());
    let left_out = ordered.len().saturating_sub(MOST_ORGANISATIONS);
    ordered.truncate(MOST_ORGANISATIONS);
    (ordered, left_out)
}

/// Searches Hugging Face, or gives the kept answer (Section 4.1.1).
///
/// # Errors
/// `Validation` on `text`, `first` or `scope`; `Limited` when a limit is reached and no answer
/// is kept; `Source` when a read fails; `Library` when the database fails.
#[expect(
    clippy::too_many_arguments,
    reason = "the source, the memory and the time are given so that the tests replace them"
)]
pub async fn search(
    db: &PgPool,
    source: &impl Source,
    memory: &Mutex<Memory>,
    request: Request,
    caller: &str,
    now: DateTime<Utc>,
) -> Result<Search, Error> {
    let settings = Settings {
        approved: library::sources(db).await?,
        community: library::community_search(db).await?,
    };
    answered(source, memory, request, &settings, caller, now).await
}

/// The hub settings that a search reads.
#[derive(Clone, Debug)]
pub struct Settings {
    pub approved: Vec<String>,
    pub community: bool,
}

/// [`search`] with the settings given.
///
/// # Errors
/// As [`search`], without `Library`.
#[expect(
    clippy::too_many_arguments,
    reason = "the source, the memory and the time are given so that the tests replace them"
)]
pub async fn answered(
    source: &impl Source,
    memory: &Mutex<Memory>,
    request: Request,
    settings: &Settings,
    caller: &str,
    now: DateTime<Utc>,
) -> Result<Search, Error> {
    let text = checked_text(&request.text)?;
    if !(1..=50).contains(&request.first) {
        return Err(Error::Validation(FieldError::new(
            "first",
            "Ask for 1 to 50 repositories.",
        )));
    }
    if request.scope == Scope::Community && !settings.community {
        return Err(Error::Validation(FieldError::new(
            "scope",
            "The community search is off. A person can turn it on.",
        )));
    }
    let approved = &settings.approved;
    let (organisations, left_out) = match request.scope {
        Scope::Approved => searched(approved),
        Scope::Community => (Vec::new(), 0),
    };
    let key = memory::Key::new(request.scope, &organisations, request.sort, &text);
    let (found, read_at) = read_or_keep(source, memory, &key, caller, now).await?;
    let repositories = found
        .into_iter()
        .take(request.first)
        .map(|found| Listed {
            approved: approved
                .iter()
                .any(|each| each.eq_ignore_ascii_case(&found.organisation)),
            featured: FEATURED.contains(&found.repository.as_str()),
            found,
        })
        .collect();
    Ok(Search {
        repositories,
        read_at,
        organisations_left_out: left_out,
    })
}

#[expect(
    clippy::too_many_arguments,
    reason = "the source, the memory and the time are given so that the tests replace them"
)]
async fn read_or_keep(
    source: &impl Source,
    memory: &Mutex<Memory>,
    key: &memory::Key,
    caller: &str,
    now: DateTime<Utc>,
) -> Result<(Vec<Found>, DateTime<Utc>), Error> {
    {
        let mut kept = memory
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        if let Some(answer) = kept.kept(key, now) {
            return Ok(answer);
        }
        if !kept.admit(caller, key.organisations().len().max(1), now) {
            return Err(Error::Limited);
        }
    }
    let found = read_all(source, key).await?;
    memory
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .keep(key.clone(), found.clone(), now);
    Ok((found, now))
}

/// One read for each organisation, at most 2 at the same time, merged by the sort.
async fn read_all(source: &impl Source, key: &memory::Key) -> Result<Vec<Found>, Error> {
    let authors: Vec<Option<&str>> = if key.organisations().is_empty() {
        vec![None]
    } else {
        key.organisations()
            .iter()
            .map(|each| Some(each.as_str()))
            .collect()
    };
    let mut lists = Vec::new();
    for pair in authors.chunks(2) {
        let reads = pair
            .iter()
            .map(|author| source.models(*author, key.text(), key.sort()));
        for body in futures_util::future::try_join_all(reads).await? {
            lists.push(answer::parse(&body)?);
        }
    }
    Ok(answer::merge(lists, key.sort()))
}
