//! The answer of `/api/models`: the entries that the hub keeps, and the merge of the lists
//! (Section 4.1.1). Each text value is data from Hugging Face (MCP-008).
#![expect(
    clippy::unused_async_trait_impl,
    reason = "the async-graphql Enum derive generates async trait impls"
)]

use std::cmp::Ordering;

use chrono::{DateTime, Utc};
use serde::Deserialize;

use super::source::SourceError;
use crate::fleet::compute::library::{self, Format};

/// At most this many entries in one answer; more is a failure, not a cut list.
pub const MOST_ENTRIES: usize = 100;
const LONGEST_TAG: usize = 64;

/// Where a search looks.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, async_graphql::Enum)]
#[graphql(name = "ModelHubScope")]
pub enum Scope {
    Approved,
    Community,
}

/// The order of the results, largest or newest first.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, async_graphql::Enum)]
#[graphql(name = "ModelHubSort")]
pub enum Sort {
    Downloads,
    Likes,
    Trending,
    Newest,
}

impl Sort {
    /// The value of `sort` that Hugging Face takes.
    #[must_use]
    pub const fn field(self) -> &'static str {
        match self {
            Self::Downloads => "downloads",
            Self::Likes => "likes",
            Self::Trending => "trendingScore",
            Self::Newest => "createdAt",
        }
    }
}

/// A repository that the hub keeps from an answer.
#[derive(Clone, Debug, PartialEq)]
pub struct Found {
    pub repository: String,
    pub organisation: String,
    pub formats: Vec<Format>,
    pub downloads: i32,
    pub likes: i32,
    pub trending: f64,
    pub task: Option<String>,
    pub base_model: Option<String>,
    pub licence: Option<String>,
    pub created_at: Option<DateTime<Utc>>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Entry {
    id: String,
    #[serde(default)]
    private: bool,
    #[serde(default)]
    downloads: u64,
    #[serde(default)]
    likes: u64,
    #[serde(default)]
    trending_score: f64,
    #[serde(default)]
    tags: Vec<String>,
    #[serde(default, rename = "pipeline_tag")]
    pipeline_tag: Option<String>,
    created_at: Option<DateTime<Utc>>,
}

/// The entries of one answer that the hub keeps.
///
/// # Errors
/// `Unreadable` when the body is not a list of entries or has more than [`MOST_ENTRIES`].
pub fn parse(body: &[u8]) -> Result<Vec<Found>, SourceError> {
    let entries: Vec<serde_json::Value> =
        serde_json::from_slice(body).map_err(|_| SourceError::Unreadable)?;
    if entries.len() > MOST_ENTRIES {
        return Err(SourceError::Unreadable);
    }
    Ok(entries
        .into_iter()
        .filter_map(|value| serde_json::from_value::<Entry>(value).ok())
        .filter_map(kept)
        .collect())
}

fn kept(entry: Entry) -> Option<Found> {
    if entry.private || !library::is_repository(&entry.id) {
        return None;
    }
    let formats = formats(&entry.tags);
    if formats.is_empty() {
        return None;
    }
    let organisation = entry.id.split_once('/')?.0.to_owned();
    let tagged = |prefix: &str| {
        entry
            .tags
            .iter()
            .find_map(|tag| tag.strip_prefix(prefix).map(str::to_owned))
    };
    Some(Found {
        organisation,
        formats,
        downloads: clamp(entry.downloads),
        likes: clamp(entry.likes),
        trending: if entry.trending_score.is_finite() {
            entry.trending_score
        } else {
            0.0
        },
        task: entry.pipeline_tag.filter(|tag| is_tag(tag)),
        base_model: tagged("base_model:")
            .filter(|base| !base.contains(':') && library::is_repository(base)),
        licence: tagged("license:").filter(|tag| is_tag(tag)),
        created_at: entry.created_at,
        repository: entry.id,
    })
}

fn formats(tags: &[String]) -> Vec<Format> {
    [
        ("gguf", Format::Gguf),
        ("mlx", Format::Mlx),
        ("safetensors", Format::Safetensors),
    ]
    .into_iter()
    .filter(|(tag, _)| tags.iter().any(|each| each == tag))
    .map(|(_, format)| format)
    .collect()
}

fn is_tag(text: &str) -> bool {
    (1..=LONGEST_TAG).contains(&text.len())
        && text.bytes().all(|each| {
            each.is_ascii_lowercase() || each.is_ascii_digit() || b"._-".contains(&each)
        })
}

fn clamp(count: u64) -> i32 {
    i32::try_from(count).unwrap_or(i32::MAX)
}

/// The lists in one list, by the field of the sort, largest first, then by repository.
#[must_use]
pub fn merge(lists: Vec<Vec<Found>>, sort: Sort) -> Vec<Found> {
    let mut all: Vec<Found> = lists.into_iter().flatten().collect();
    all.sort_by(|a, b| by(sort, b, a).then_with(|| a.repository.cmp(&b.repository)));
    all.dedup_by(|a, b| a.repository == b.repository);
    all
}

fn by(sort: Sort, a: &Found, b: &Found) -> Ordering {
    match sort {
        Sort::Downloads => a.downloads.cmp(&b.downloads),
        Sort::Likes => a.likes.cmp(&b.likes),
        Sort::Trending => a.trending.total_cmp(&b.trending),
        Sort::Newest => a.created_at.cmp(&b.created_at),
    }
}
