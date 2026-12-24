mod listing;
#[cfg(test)]
mod tests;

use crate::{Error, Result, command};
use anima_os_hardware::ProfileSet;
pub(crate) use anima_os_maintenance::cutover::valid_system;
use base64::Engine as _;
pub use listing::Listing;
use serde::{Deserialize, Serialize};
use std::{
    io::{Read as _, Write},
    path::Path,
    time::{Duration, SystemTime},
};

pub const CHANNEL: &str = "https://releases.anima.ing/os/preview/x86_64-linux/";
/// The installed system names its set of hardware profiles here (`os/modules/hardware.nix`).
const INSTALLED_PROFILES: &str = "/etc/anima-hardware-profiles";
/// The publisher (`os/updates/feed.py`) sends the same identity; Cloudflare refuses a default one.
pub const USER_AGENT: &str = "AnimaOS-Updater/2";
/// A signed feed that claims a longer life than this is a publishing mistake.
const LONGEST_VALIDITY: u64 = 400 * 86_400;
/// The issue time of the newest signed feed that this device read (AOS-027).
const SEEN: &str = "/persist/anima-updates/feed-seen.json";
/// No single read of the feed or the archive may wait longer than this.
pub const READ_TIMEOUT: Duration = Duration::from_secs(30);

/// The signed feed that a device follows (OD-AOS14 A).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Feed {
    /// A system installed before the hardware profiles has no profiles file. It follows the one
    /// feed of the system with every profile, at the address that it always used.
    Legacy,
    /// The feed of one set of hardware profiles, under `sets/<set>/`.
    Set(ProfileSet),
}

impl Feed {
    /// The feed of a system whose profiles file holds `installed`, or that has no such file (`None`).
    pub fn of_installed(installed: Option<&str>) -> Result<Self> {
        installed.map_or(Ok(Self::Legacy), |text| {
            text.parse()
                .map(Self::Set)
                .map_err(|_| Error::Refused("The installed set of hardware profiles is invalid."))
        })
    }

    fn folder(&self) -> String {
        match self {
            Self::Legacy => CHANNEL.to_owned(),
            Self::Set(set) => format!("{CHANNEL}sets/{set}/"),
        }
    }

    /// The address of the format 2 feed (AOS-027); this updater reads only it.
    pub fn listing(&self) -> String {
        format!("{}feed-2.json", self.folder())
    }

    /// The only address that a release of `version` in this feed may name.
    fn archive(&self, version: &str) -> String {
        format!("{}{version}/system.nar.xz", self.folder())
    }

    /// The set that a signed release of this feed must name; a legacy release names none.
    fn profiles(&self) -> Option<String> {
        match self {
            Self::Legacy => None,
            Self::Set(set) => Some(set.to_string()),
        }
    }
}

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
    /// The set of hardware profiles of the system (OD-AOS14 A). A legacy release has none: an
    /// updater before the sets refuses each field that it does not know.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub profiles: Option<String>,
}

impl Release {
    fn validate(&self, feed: &Feed, now: u64) -> Result<()> {
        // Format 2 always signs a lifetime (AOS-027).
        if !matches!((self.format, self.issued_at), (1, _) | (2, Some(_)))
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
            || self.url != feed.archive(&self.version)
            || self.profiles != feed.profiles()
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

/// The feed of this device, from the profiles file of the installed system.
pub fn installed() -> Result<Feed> {
    // A link into the Nix store, so it is opened through the link; Nix writes one short line.
    let text = match std::fs::File::open(INSTALLED_PROFILES) {
        Ok(file) => {
            let mut bytes = Vec::new();
            file.take(65).read_to_end(&mut bytes)?;
            let text = String::from_utf8(bytes)
                .ok()
                .filter(|text| text.len() <= 64);
            Some(text.ok_or(Error::Refused(
                "The installed set of hardware profiles is invalid.",
            ))?)
        }
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => None,
        Err(error) => return Err(error.into()),
    };
    Feed::of_installed(text.as_deref())
}

/// The payload of a signed envelope, once `key` proves its signature.
async fn signed_payload(envelope: &[u8], key: &Path) -> Result<Vec<u8>> {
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
    Ok(payload)
}

/// The format 1 release that a signed `latest.json` authorizes.
pub async fn verify(envelope: &[u8], key: &Path, feed: &Feed, now: u64) -> Result<Release> {
    let release: Release = serde_json::from_slice(&signed_payload(envelope, key).await?)?;
    release.validate(feed, now)?;
    Ok(release)
}

/// The format 2 feed that a signed `feed-2.json` authorizes.
pub async fn verify_listing(envelope: &[u8], key: &Path, feed: &Feed, now: u64) -> Result<Listing> {
    let listing: Listing = serde_json::from_slice(&signed_payload(envelope, key).await?)?;
    listing.validate(feed, now)?;
    Ok(listing)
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

/// The signed format 2 feed of this device, read now (AOS-027).
pub async fn listing() -> Result<Listing> {
    let feed = installed()?;
    let request = async {
        let mut response = response(&client()?, &feed.listing(), 0).await?;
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
        verify_listing(&bytes, key.path(), &feed, now()?).await
    };
    let listing = tokio::time::timeout(Duration::from_secs(30), request)
        .await
        .map_err(|_| Error::Refused("The update check timed out."))??;
    seen(listing.issued_at)?;
    Ok(listing)
}

/// A signed feed older than one this device already read could hide a withdrawal: refuse it.
fn seen(issued_at: u64) -> Result<()> {
    let path = Path::new(SEEN);
    let last = match crate::state::read_bounded(path, 256) {
        Ok(bytes) => serde_json::from_slice::<serde_json::Value>(&bytes)?["issuedAt"]
            .as_u64()
            .unwrap_or(0),
        Err(Error::Io(error)) if error.kind() == std::io::ErrorKind::NotFound => 0,
        Err(error) => return Err(error),
    };
    if issued_at < last {
        return Err(Error::Refused(
            "The update server offered an older signed feed than this device already read.",
        ));
    }
    if issued_at > last {
        crate::state::atomic(
            path,
            &serde_json::to_vec(&serde_json::json!({"issuedAt": issued_at}))?,
        )?;
    }
    Ok(())
}

fn text(path: &Path) -> Result<&str> {
    path.to_str()
        .ok_or(Error::Refused("The verification path is invalid."))
}
