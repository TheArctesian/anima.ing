//! The I/O edge of the search: `GET https://huggingface.co/api/models` (Section 4.1.1). No token,
//! no cookie, no proxy, no redirect, TLS with the system roots, 5 s to connect, 10 s in all, at
//! most 2 MiB. The messages hold no search text (LOG-007).

use std::{future::Future, time::Duration};

use reqwest::{Client, StatusCode, Url, redirect::Policy};

use super::answer::{MOST_ENTRIES, Sort};

const ORIGIN: &str = "https://huggingface.co/api/models";
const LONGEST_ANSWER: usize = 2 * 1024 * 1024;
const EXPANDED: [&str; 7] = [
    "downloads",
    "likes",
    "tags",
    "pipeline_tag",
    "createdAt",
    "private",
    "trendingScore",
];

#[derive(Debug, thiserror::Error)]
pub enum SourceError {
    #[error("Hugging Face did not answer as expected")]
    Unavailable,
    #[error("the answer of Hugging Face is larger than the hub reads")]
    TooLarge,
    #[error("the answer of Hugging Face cannot be read")]
    Unreadable,
}

pub trait Source: Sync {
    /// The body of one search of `/api/models`: one author or none, the text, the sort.
    fn models(
        &self,
        author: Option<&str>,
        text: &str,
        sort: Sort,
    ) -> impl Future<Output = Result<Vec<u8>, SourceError>> + Send;
}

pub struct HuggingFaceSearch {
    client: Client,
}

impl HuggingFaceSearch {
    /// # Errors
    /// `Unavailable` when the HTTP client cannot be built.
    pub fn new() -> Result<Self, SourceError> {
        let client = Client::builder()
            .https_only(true)
            .redirect(Policy::none())
            .no_proxy()
            .connect_timeout(Duration::from_secs(5))
            .timeout(Duration::from_secs(10))
            .user_agent(concat!("Anima-hub/", env!("CARGO_PKG_VERSION")))
            .build()
            .map_err(|_| SourceError::Unavailable)?;
        Ok(Self { client })
    }
}

/// The address of one search; the URL encoder writes each value, so no value adds a parameter.
///
/// # Errors
/// `Unavailable` when the fixed origin does not parse.
pub fn address(author: Option<&str>, text: &str, sort: Sort) -> Result<Url, SourceError> {
    let mut url = Url::parse(ORIGIN).map_err(|_| SourceError::Unavailable)?;
    {
        let mut query = url.query_pairs_mut();
        if let Some(author) = author {
            query.append_pair("author", author);
        }
        if !text.is_empty() {
            query.append_pair("search", text);
        }
        query
            .append_pair("sort", sort.field())
            .append_pair("direction", "-1")
            .append_pair("limit", &MOST_ENTRIES.to_string());
        for field in EXPANDED {
            query.append_pair("expand[]", field);
        }
    }
    Ok(url)
}

impl Source for HuggingFaceSearch {
    async fn models(
        &self,
        author: Option<&str>,
        text: &str,
        sort: Sort,
    ) -> Result<Vec<u8>, SourceError> {
        let url = address(author, text, sort)?;
        let mut answer = self
            .client
            .get(url)
            .send()
            .await
            .map_err(|_| SourceError::Unavailable)?;
        if answer.status() != StatusCode::OK {
            return Err(SourceError::Unavailable);
        }
        let mut body = Vec::new();
        while let Some(chunk) = answer.chunk().await.map_err(|_| SourceError::Unavailable)? {
            body.extend_from_slice(&chunk);
            if body.len() > LONGEST_ANSWER {
                return Err(SourceError::TooLarge);
            }
        }
        Ok(body)
    }
}
