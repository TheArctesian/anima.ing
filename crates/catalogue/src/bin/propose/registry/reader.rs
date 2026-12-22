//! One GET at a registry, with the anonymous token that the registry asks for, and the list of
//! the tags of a repository, page by page.

use std::collections::HashMap;

use catalogue::proposals::NotRead;
use reqwest::{
    Client, Response, StatusCode, Url,
    header::{ACCEPT, AUTHORIZATION, LINK, WWW_AUTHENTICATE},
};
use serde::Deserialize;

use super::Place;

/// The hosts that may give a token to read one of the registries.
const TOKEN_HOSTS: [&str; 6] = [
    "auth.docker.io",
    "ghcr.io",
    "lscr.io",
    "quay.io",
    "cgr.dev",
    "mcr.microsoft.com",
];
const PAGES: usize = 200;
const PAGE_CAP: usize = 16 << 20;
const TOKEN_CAP: usize = 64 << 10;

#[derive(Deserialize)]
struct Token {
    token: Option<String>,
    access_token: Option<String>,
}

#[derive(Deserialize)]
struct Page {
    tags: Option<Vec<String>>,
}

/// The bytes of `response`, refused past `cap`.
pub(super) async fn body(mut response: Response, cap: usize) -> Result<Vec<u8>, NotRead> {
    let mut body = Vec::new();
    while let Some(chunk) = response.chunk().await.map_err(|_| NotRead::Failed)? {
        if chunk.len() > cap - body.len() {
            return Err(NotRead::Failed);
        }
        body.extend_from_slice(&chunk);
    }
    Ok(body)
}

/// The address of the token of a `Bearer` challenge, at a host of [`TOKEN_HOSTS`].
fn token_url(challenge: &str) -> Option<Url> {
    let mut realm = None;
    let mut query = Vec::new();
    for part in challenge.strip_prefix("Bearer ")?.split(',') {
        let (key, value) = part.trim().split_once('=')?;
        let value = value.trim_matches('"');
        if key == "realm" {
            realm = Some(value);
        } else {
            query.push((key, value));
        }
    }
    let mut url = Url::parse(realm?).ok()?;
    let known = url.scheme() == "https"
        && url
            .host_str()
            .is_some_and(|host| TOKEN_HOSTS.contains(&host));
    url.query_pairs_mut().extend_pairs(query);
    known.then_some(url)
}

/// A refusal of the registry, said once on the standard error.
pub(super) fn failed(host: &str, status: StatusCode) -> NotRead {
    eprintln!("propose: {host} answered {status}");
    NotRead::Failed
}

/// The next page of a list of tags, at the same place.
fn next_page(response: &Response, place: &Place) -> Option<String> {
    let link = response.headers().get(LINK)?.to_str().ok()?;
    let target = link
        .split(';')
        .next()?
        .trim()
        .strip_prefix('<')?
        .strip_suffix('>')?;
    (target.starts_with(&format!("/v2/{}/tags/list?", place.path)))
        .then(|| format!("https://{}{target}", place.host))
}

/// The reads of one call, with the token of each repository that needed one.
pub(super) struct Reader<'a> {
    pub(super) client: &'a Client,
    pub(super) tokens: &'a mut HashMap<String, String>,
}

impl Reader<'_> {
    async fn token(&self, challenge: &str) -> Result<String, NotRead> {
        let url = token_url(challenge).ok_or(NotRead::Failed)?;
        let response = self
            .client
            .get(url)
            .send()
            .await
            .map_err(|_| NotRead::Failed)?;
        if response.status() != StatusCode::OK {
            return Err(NotRead::Failed);
        }
        let answer: Token = serde_json::from_slice(&body(response, TOKEN_CAP).await?)
            .map_err(|_| NotRead::Failed)?;
        let token = answer.token.or(answer.access_token).unwrap_or_default();
        let plain = !token.is_empty() && token.bytes().all(|byte| byte.is_ascii_graphic());
        plain.then_some(token).ok_or(NotRead::Failed)
    }

    /// A GET at the place, with a token when the registry asks for one.
    pub(super) async fn get(
        &mut self,
        place: &Place,
        url: &str,
        accept: &str,
    ) -> Result<Response, NotRead> {
        let key = format!("{}/{}", place.host, place.path);
        loop {
            let mut request = self.client.get(url).header(ACCEPT, accept);
            if let Some(token) = self.tokens.get(&key) {
                request = request.header(AUTHORIZATION, format!("Bearer {token}"));
            }
            let response = request.send().await.map_err(|_| NotRead::Failed)?;
            if response.status() != StatusCode::UNAUTHORIZED || self.tokens.contains_key(&key) {
                return Ok(response);
            }
            let challenge = (response.headers().get(WWW_AUTHENTICATE))
                .and_then(|value| value.to_str().ok())
                .ok_or(NotRead::Failed)?
                .to_owned();
            let token = self.token(&challenge).await?;
            self.tokens.insert(key.clone(), token);
        }
    }

    pub(super) async fn tags(&mut self, place: &Place) -> Result<Vec<String>, NotRead> {
        let mut url = format!("https://{}/v2/{}/tags/list?n=1000", place.host, place.path);
        let mut tags = Vec::new();
        for _ in 0..PAGES {
            let response = self.get(place, &url, "application/json").await?;
            if response.status() != StatusCode::OK {
                return Err(failed(place.host, response.status()));
            }
            let next = next_page(&response, place);
            let page: Page = serde_json::from_slice(&body(response, PAGE_CAP).await?)
                .map_err(|_| NotRead::Failed)?;
            tags.extend(page.tags.unwrap_or_default());
            match next {
                Some(next) => url = next,
                None => return Ok(tags),
            }
        }
        Err(NotRead::Failed)
    }
}
