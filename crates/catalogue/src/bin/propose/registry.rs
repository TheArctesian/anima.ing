//! The registries over HTTPS, with no account and no pull (HOST-067): the tags of a repository,
//! the index or manifest of one tag, and the small configuration of one image. No layer is read.
//! Each digest is the SHA-256 of the bytes that the registry gives, so a reply cannot name a
//! different image.

mod documents;
mod reader;

use std::{collections::HashMap, time::Duration};

use catalogue::proposals::{Manifest, NotRead, Registry};
use chrono::{DateTime, Utc};
use reader::Reader;
use reqwest::Client;
use tokio::runtime::{Builder, Runtime};

const LIMIT: Duration = Duration::from_secs(30);
const DOCKER_HUB: &str = "registry-1.docker.io";
/// The registries that the tool reads.
const REGISTRIES: [&str; 6] = [
    DOCKER_HUB,
    "ghcr.io",
    "lscr.io",
    "quay.io",
    "cgr.dev",
    "mcr.microsoft.com",
];

#[derive(Debug, thiserror::Error)]
pub enum SetupError {
    #[error("the runtime of the reads cannot start")]
    Runtime(#[from] std::io::Error),
    #[error("the client of the registries cannot start")]
    Client(#[from] reqwest::Error),
}

/// A repository as a host and a path at it: `ollama/ollama` is `library/`-less Docker Hub.
struct Place {
    host: &'static str,
    path: String,
}

fn part_ok(part: &str) -> bool {
    !part.is_empty()
        && part.bytes().all(|byte| {
            byte.is_ascii_lowercase() || byte.is_ascii_digit() || b"._-".contains(&byte)
        })
}

fn tag_ok(tag: &str) -> bool {
    tag.len() <= 128
        && tag
            .bytes()
            .next()
            .is_some_and(|first| first.is_ascii_alphanumeric() || first == b'_')
        && tag
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || b"._-".contains(&byte))
}

fn is_digest(text: &str) -> bool {
    (text.strip_prefix("sha256:")).is_some_and(|hex| {
        hex.len() == 64
            && hex
                .bytes()
                .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
    })
}

fn place(repository: &str) -> Option<Place> {
    let (first, rest) = repository.split_once('/').unwrap_or(("", repository));
    let (host, path) = if first.contains('.') || first.contains(':') {
        (first, rest)
    } else {
        ("docker.io", repository)
    };
    let host = match host {
        "docker.io" | "index.docker.io" => DOCKER_HUB,
        other => REGISTRIES.into_iter().find(|known| *known == other)?,
    };
    let path = if host == DOCKER_HUB && !path.contains('/') {
        format!("library/{path}")
    } else {
        path.to_owned()
    };
    path.split('/').all(part_ok).then_some(Place { host, path })
}

/// The registries, read one request at a time.
pub struct Network {
    runtime: Runtime,
    client: Client,
    tokens: HashMap<String, String>,
}

impl Network {
    pub fn new() -> Result<Self, SetupError> {
        let runtime = Builder::new_current_thread().enable_all().build()?;
        let client = Client::builder()
            .use_rustls_tls()
            .https_only(true)
            .user_agent("anima-catalogue-propose")
            .timeout(LIMIT)
            .build()?;
        Ok(Self {
            runtime,
            client,
            tokens: HashMap::new(),
        })
    }

    fn reader(&mut self) -> (Reader<'_>, &Runtime) {
        let reader = Reader {
            client: &self.client,
            tokens: &mut self.tokens,
        };
        (reader, &self.runtime)
    }
}

impl Registry for Network {
    fn tags(&mut self, repository: &str) -> Result<Vec<String>, NotRead> {
        let place = place(repository).ok_or(NotRead::Registry)?;
        let (mut reader, runtime) = self.reader();
        runtime.block_on(reader.tags(&place))
    }

    fn manifest(&mut self, repository: &str, tag: &str) -> Result<Manifest, NotRead> {
        let place = place(repository).ok_or(NotRead::Registry)?;
        if !tag_ok(tag) {
            return Err(NotRead::Missing);
        }
        let (mut reader, runtime) = self.reader();
        runtime.block_on(reader.manifest(&place, tag))
    }

    fn built(
        &mut self,
        repository: &str,
        reference: &str,
    ) -> Result<Option<DateTime<Utc>>, NotRead> {
        let place = place(repository).ok_or(NotRead::Registry)?;
        if !tag_ok(reference) && !is_digest(reference) {
            return Err(NotRead::Missing);
        }
        let (mut reader, runtime) = self.reader();
        runtime.block_on(reader.built(&place, reference))
    }
}
