#[cfg(test)]
mod tests;

use crate::{Error, Result, command};
pub(crate) use anima_os_maintenance::cutover::valid_system;
use base64::Engine as _;
use serde::{Deserialize, Serialize};
use std::{
    io::Write,
    path::Path,
    time::{Duration, SystemTime},
};

pub const CHANNEL: &str = "https://releases.anima.ing/os/preview/x86_64-linux/";
pub const FEED: &str = "https://releases.anima.ing/os/preview/x86_64-linux/latest.json";
/// The publisher (`os/updates/feed.py`) sends the same identity; Cloudflare refuses a default one.
pub const USER_AGENT: &str = "AnimaOS-Updater/2";
/// A signed feed that claims a longer life than this is a publishing mistake.
const LONGEST_VALIDITY: u64 = 400 * 86_400;
/// No single read of the feed or the archive may wait longer than this.
pub const READ_TIMEOUT: Duration = Duration::from_secs(30);

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Envelope {
    payload: String,
    signature: String,
}

#[derive(Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Release {
    pub format: u8,
    pub version: String,
    pub arch: String,
    pub channel: String,
    pub system: String,
    pub sha256: String,
    pub bytes: u64,
    pub unpacked_bytes: u64,
    pub url: String,
    /// Unix seconds. Optional in format 1 so that a feed without it stays valid (OS3-R15).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub issued_at: Option<u64>,
    /// Unix seconds after which a device refuses this signed feed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expires_at: Option<u64>,
}

impl Release {
    fn validate(&self, now: u64) -> Result<()> {
        if self.format != 1
            || self.arch != "x86_64-linux"
            || self.channel != "preview"
            || self.version.len() != 14
            || !self.version.bytes().all(|c| c.is_ascii_digit())
            || !valid_system(&self.system)
            || self.sha256.len() != 64
            || !self
                .sha256
                .bytes()
                .all(|c| c.is_ascii_digit() || (b'a'..=b'f').contains(&c))
            || self.bytes == 0
            || self.bytes > 32 * 1024_u64.pow(3)
            || self.unpacked_bytes == 0
            || self.unpacked_bytes > 80 * 1024_u64.pow(3)
            || self.url != format!("{CHANNEL}{}/system.nar.xz", self.version)
        {
            return Err(Error::Refused(
                "The signed release is not compatible with this preview.",
            ));
        }
        validity(self.issued_at, self.expires_at, now)
    }
}

/// The signed lifetime is both times or neither; a present lifetime must hold `now`.
fn validity(issued_at: Option<u64>, expires_at: Option<u64>, now: u64) -> Result<()> {
    match (issued_at, expires_at) {
        (None, None) => Ok(()),
        (Some(issued), Some(expires))
            if issued < expires && expires - issued <= LONGEST_VALIDITY =>
        {
            if now < expires {
                Ok(())
            } else {
                Err(Error::Refused(
                    "The signed update feed has expired. The current system is unchanged.",
                ))
            }
        }
        _ => Err(Error::Refused(
            "The signed release is not compatible with this preview.",
        )),
    }
}

/// Unix seconds of the system clock.
pub fn now() -> Result<u64> {
    SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .map(|elapsed| elapsed.as_secs())
        .map_err(|_| Error::Refused("The system clock is unavailable."))
}

pub async fn verify(envelope: &[u8], key: &Path, now: u64) -> Result<Release> {
    let signed: Envelope = serde_json::from_slice(envelope)?;
    let decode = |value: &str| {
        base64::engine::general_purpose::STANDARD
            .decode(value)
            .map_err(|_| Error::Refused("The update signature envelope is invalid."))
    };
    let payload = decode(&signed.payload)?;
    let signature = decode(&signed.signature)?;
    let mut data = tempfile::NamedTempFile::new()?;
    let mut proof = tempfile::NamedTempFile::new()?;
    data.write_all(&payload)?;
    proof.write_all(&signature)?;
    command::run(
        "openssl",
        &[
            "dgst",
            "-sha256",
            "-verify",
            text(key)?,
            "-signature",
            text(proof.path())?,
            text(data.path())?,
        ],
    )
    .await
    .map_err(|_| Error::Refused("Update signature verification failed."))?;
    let release: Release = serde_json::from_slice(&payload)?;
    release.validate(now)?;
    Ok(release)
}

/// No limit on the whole transfer: a slow link must finish; each read has its own limit.
pub fn client() -> Result<reqwest::Client> {
    let mut builder = reqwest::Client::builder()
        .redirect(reqwest::redirect::Policy::none())
        .connect_timeout(READ_TIMEOUT)
        .read_timeout(READ_TIMEOUT)
        .user_agent(USER_AGENT);
    if let Some(path) = std::env::var_os("SSL_CERT_FILE") {
        let pem = crate::state::read_bounded(Path::new(&path), 1024 * 1024)?;
        builder = builder.add_root_certificate(reqwest::Certificate::from_pem(&pem)?);
    }
    Ok(builder.build()?)
}

/// Ask for the bytes from `offset` on; the caller checks whether the server honoured it.
pub async fn response(
    client: &reqwest::Client,
    url: &str,
    offset: u64,
) -> Result<reqwest::Response> {
    if !url.starts_with(CHANNEL) {
        return Err(Error::Refused(
            "The update address is outside the Anima OS preview channel.",
        ));
    }
    let mut request = client.get(url);
    if offset > 0 {
        request = request.header(reqwest::header::RANGE, format!("bytes={offset}-"));
    }
    let response = tokio::time::timeout(READ_TIMEOUT, request.send())
        .await
        .map_err(|_| Error::Refused("The update server did not answer."))??;
    // A refused range reaches the caller, which then drops the bytes it kept.
    let refused_range =
        offset > 0 && response.status() == reqwest::StatusCode::RANGE_NOT_SATISFIABLE;
    if !response.status().is_success() && !refused_range {
        return Err(Error::Refused(
            "The update server did not return the requested artifact.",
        ));
    }
    Ok(response)
}

pub async fn latest() -> Result<Release> {
    let request = async {
        let mut response = response(&client()?, FEED, 0).await?;
        let mut bytes = Vec::new();
        while let Some(chunk) = response.chunk().await? {
            if bytes.len() + chunk.len() > 65536 {
                return Err(Error::Refused("The update feed exceeds its size limit."));
            }
            bytes.extend_from_slice(&chunk);
        }
        let mut key = tempfile::NamedTempFile::new()?;
        key.write_all(include_bytes!(
            "../../../os/release/signing/preview-public.pem"
        ))?;
        verify(&bytes, key.path(), now()?).await
    };
    tokio::time::timeout(Duration::from_secs(30), request)
        .await
        .map_err(|_| Error::Refused("The update check timed out."))?
}

fn text(path: &Path) -> Result<&str> {
    path.to_str()
        .ok_or(Error::Refused("The verification path is invalid."))
}
