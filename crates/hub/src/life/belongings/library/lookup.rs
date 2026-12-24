//! LIB-002: the only outbound catalogue identifier is a validated ISBN.
use super::model::{bad, isbn};
use crate::api_errors::{ErrorCode, coded};
use async_graphql::{Result, SimpleObject};
use serde_json::Value;
use std::time::Duration;

#[derive(SimpleObject)]
#[graphql(name = "LibraryMatch")]
pub(super) struct Match {
    isbn: String,
    title: String,
    author: String,
    edition_year: Option<i32>,
    pages: Option<i32>,
    cover_jpeg: Option<String>,
}
fn unavailable() -> async_graphql::Error {
    coded(
        "Open Library is unavailable. Enter the edition manually.",
        ErrorCode::Unavailable,
    )
}
pub(super) async fn lookup(value: &str, with_cover: bool) -> Result<Option<Match>> {
    let code = isbn(value).ok_or_else(|| bad("isbn"))?;
    let key = format!("ISBN:{code}");
    let url = format!("https://openlibrary.org/api/books?bibkeys={key}&format=json&jscmd=data");
    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(10))
        .redirect(reqwest::redirect::Policy::none())
        .user_agent("Anima-Library/1.0 (https://anima.ing)")
        .build()
        .map_err(|_| unavailable())?;
    let mut response = client
        .get(url)
        .send()
        .await
        .and_then(reqwest::Response::error_for_status)
        .map_err(|_| unavailable())?;
    let mut body = Vec::new();
    while let Some(bytes) = response.chunk().await.map_err(|_| unavailable())? {
        if body.len() + bytes.len() > 512 * 1024 {
            return Err(unavailable());
        }
        body.extend_from_slice(&bytes);
    }
    let root: Value = serde_json::from_slice(&body).map_err(|_| unavailable())?;
    let book = &root[key];
    let Some(title) = book["title"].as_str() else {
        return Ok(None);
    };
    let authors = book["authors"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|a| a["name"].as_str())
        .collect::<Vec<_>>()
        .join(", ");
    let year = book["publish_date"].as_str().and_then(|s| {
        s.split(|c: char| !c.is_ascii_digit())
            .find(|y| y.len() == 4)?
            .parse()
            .ok()
    });
    Ok(Some(Match {
        cover_jpeg: if with_cover { cover(&code).await } else { None },
        isbn: code,
        title: title.to_owned(),
        author: authors,
        edition_year: year,
        pages: book["number_of_pages"]
            .as_i64()
            .and_then(|n| i32::try_from(n).ok()),
    }))
}

// Open Library may redirect a cover to an Internet Archive image server. A missing
// cover must never prevent editing the bibliographic record.
async fn cover(isbn: &str) -> Option<String> {
    use base64::{Engine as _, engine::general_purpose::STANDARD};
    let redirects = reqwest::redirect::Policy::custom(|attempt| {
        let url = attempt.url();
        let host = url.host_str().unwrap_or_default();
        if attempt.previous().len() < 4
            && url.scheme() == "https"
            && url.port().is_none()
            && url.username().is_empty()
            && url.password().is_none()
            && (host == "covers.openlibrary.org"
                || host == "archive.org"
                || host.ends_with(".archive.org"))
        {
            attempt.follow()
        } else {
            attempt.stop()
        }
    });
    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(8))
        .redirect(redirects)
        .user_agent("Anima-Library/1.0 (https://anima.ing)")
        .build()
        .ok()?;
    let mut response = client
        .get(format!(
            "https://covers.openlibrary.org/b/isbn/{isbn}-L.jpg?default=false"
        ))
        .send()
        .await
        .ok()?;
    if !response.status().is_success() {
        return None;
    }
    let mut bytes = Vec::new();
    while let Some(part) = response.chunk().await.ok()? {
        if bytes.len() + part.len() > 640_000 {
            return None;
        }
        bytes.extend_from_slice(&part);
    }
    (bytes.len() > 800 && bytes.starts_with(&[255, 216, 255])).then(|| STANDARD.encode(bytes))
}
