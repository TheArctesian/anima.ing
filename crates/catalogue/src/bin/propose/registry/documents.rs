//! The index or manifest of one reference and the configuration of one image: their digests,
//! their processor types and the time the image was built. Each document is refused when its
//! bytes do not have the digest that names it.

use std::fmt::Write as _;

use catalogue::proposals::{Manifest, NotRead};
use chrono::{DateTime, Utc};
use reqwest::StatusCode;
use serde::Deserialize;
use sha2::{Digest as _, Sha256};

use super::{
    Place, is_digest,
    reader::{Reader, body, failed},
};

const MANIFESTS: &str = "application/vnd.oci.image.index.v1+json, \
     application/vnd.docker.distribution.manifest.list.v2+json, \
     application/vnd.oci.image.manifest.v1+json, \
     application/vnd.docker.distribution.manifest.v2+json";
const CAP: usize = 4 << 20;

#[derive(Deserialize)]
struct Platform {
    os: String,
    architecture: String,
    variant: Option<String>,
}

impl Platform {
    fn text(&self) -> String {
        match &self.variant {
            Some(variant) => format!("{}/{}/{variant}", self.os, self.architecture),
            None => format!("{}/{}", self.os, self.architecture),
        }
    }
}

#[derive(Deserialize)]
struct Listed {
    digest: String,
    platform: Option<Platform>,
}

#[derive(Deserialize)]
struct Blob {
    digest: String,
}

/// An index lists its manifests; a manifest of one image names its configuration.
#[derive(Deserialize)]
struct Document {
    manifests: Option<Vec<Listed>>,
    config: Option<Blob>,
}

#[derive(Deserialize)]
struct Config {
    #[serde(flatten)]
    platform: Platform,
    created: Option<String>,
}

fn digest(bytes: &[u8]) -> String {
    let mut digest = String::from("sha256:");
    for byte in Sha256::digest(bytes) {
        write!(digest, "{byte:02x}").expect("a String takes text");
    }
    digest
}

/// The first Linux image of an index: `linux/amd64` when it lists one.
fn first_linux(listed: &[Listed]) -> Option<&str> {
    let linux = |architecture: Option<&str>| {
        (listed.iter()).find(|listed| {
            listed.platform.as_ref().is_some_and(|platform| {
                platform.os == "linux"
                    && architecture.is_none_or(|wanted| platform.architecture == wanted)
            })
        })
    };
    let found = linux(Some("amd64")).or_else(|| linux(None))?;
    is_digest(&found.digest).then_some(found.digest.as_str())
}

impl Reader<'_> {
    /// The digest and the bytes of the index or manifest of `reference`, a tag or a digest.
    async fn document(
        &mut self,
        place: &Place,
        reference: &str,
    ) -> Result<(String, Vec<u8>), NotRead> {
        let url = format!(
            "https://{}/v2/{}/manifests/{reference}",
            place.host, place.path
        );
        let response = self.get(place, &url, MANIFESTS).await?;
        match response.status() {
            StatusCode::OK => {}
            StatusCode::NOT_FOUND => return Err(NotRead::Missing),
            other => return Err(failed(place.host, other)),
        }
        let named = (response.headers().get("docker-content-digest"))
            .and_then(|value| value.to_str().ok())
            .map(str::to_owned);
        let bytes = body(response, CAP).await?;
        let found = digest(&bytes);
        let asked = is_digest(reference).then_some(reference);
        if named.is_some_and(|named| named != found) || asked.is_some_and(|asked| asked != found) {
            return Err(NotRead::Failed);
        }
        Ok((found, bytes))
    }

    /// The configuration of one image, at the digest that its manifest names.
    async fn config(&mut self, place: &Place, config: &str) -> Result<Config, NotRead> {
        if !is_digest(config) {
            return Err(NotRead::Failed);
        }
        let url = format!("https://{}/v2/{}/blobs/{config}", place.host, place.path);
        let response = self.get(place, &url, "*/*").await?;
        if response.status() != StatusCode::OK {
            return Err(failed(place.host, response.status()));
        }
        let bytes = body(response, CAP).await?;
        if digest(&bytes) != config {
            return Err(NotRead::Failed);
        }
        serde_json::from_slice(&bytes).map_err(|_| NotRead::Failed)
    }

    pub(super) async fn manifest(&mut self, place: &Place, tag: &str) -> Result<Manifest, NotRead> {
        let (digest, bytes) = self.document(place, tag).await?;
        let document: Document = serde_json::from_slice(&bytes).map_err(|_| NotRead::Failed)?;
        let platforms = match (document.manifests, document.config) {
            (Some(listed), _) => listed
                .iter()
                .filter_map(|listed| listed.platform.as_ref())
                .map(Platform::text)
                .collect(),
            (None, Some(config)) => vec![self.config(place, &config.digest).await?.platform.text()],
            (None, None) => Vec::new(),
        };
        Ok(Manifest { digest, platforms })
    }

    pub(super) async fn built(
        &mut self,
        place: &Place,
        reference: &str,
    ) -> Result<Option<DateTime<Utc>>, NotRead> {
        let (_, bytes) = self.document(place, reference).await?;
        let mut document: Document = serde_json::from_slice(&bytes).map_err(|_| NotRead::Failed)?;
        if let Some(listed) = &document.manifests {
            let image = first_linux(listed).ok_or(NotRead::Failed)?.to_owned();
            let (_, bytes) = self.document(place, &image).await?;
            document = serde_json::from_slice(&bytes).map_err(|_| NotRead::Failed)?;
        }
        let config = document.config.ok_or(NotRead::Failed)?;
        let Some(created) = self.config(place, &config.digest).await?.created else {
            return Ok(None);
        };
        let created = DateTime::parse_from_rfc3339(&created).map_err(|_| NotRead::Failed)?;
        Ok(Some(created.with_timezone(&Utc)))
    }
}
