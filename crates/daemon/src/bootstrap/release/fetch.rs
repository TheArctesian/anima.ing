//! The fetch of a release into a folder, by the account of the daemon, never by root
//! (the operator's answer on the report of U28). From the machine's own hub over the routes of K8 Section 8.3, with the
//! hub address, the token and the device key of the daemon's own files, which stay in this process;
//! or from the release host. Nothing here checks the bytes: root checks them after this process ends
//! (ROL-010). No line names the hub, the token, a route or a body (LOG-007).

use std::fs::File;
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::time::Duration;

use daemon_core::wire::{
    DaemonToken, MAX_RECORD_BYTES, MAX_SIGNATURE_BYTES, RefusalCode, UpdateRequest,
};
use release_record::{RECORD_FILE, SIGNATURE_FILE};
use reqwest::{Client, Url, redirect};

use crate::config::home::Home;
use crate::device_key::KeyStore;
use crate::hub::answer::Answer;
use crate::hub::{HubClient, TIMEOUT};
use crate::token_store::TokenStore;

/// The release host of the stable releases (ROL-005): `<target>/<version>/<file>`.
pub const RELEASE_HOST: &str = "https://releases.anima.ing/";

/// The largest program file that is fetched (K8 Section 8.3); root reads only the size of the record.
pub const MAX_FILE_BYTES: u64 = 256 * 1024 * 1024;

/// How long the fetch of the file from the release host may take.
const FILE_DEADLINE: Duration = Duration::from_mins(10);

/// Where the release comes from.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Source {
    /// The machine's own hub, with the daemon's token.
    Hub,
    /// The release host at this base address.
    ReleaseHost(Url),
}

/// Why the fetch gave no release. Each is a fixed text and an exit status of the fetch process, so
/// root reads nothing but the status from it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum FetchError {
    #[error("the daemon's configuration or token does not read: is the daemon enrolled?")]
    NotEnrolled,
    #[error(
        "the hub does not give this release to this machine (404 NO_RELEASE): the hub may not hold U6-hub yet, or this version is not the one that it would tell this machine; run again with --from-release-host"
    )]
    NoRelease,
    #[error("the hub refused the token of this daemon: enrol it again")]
    Token,
    #[error("the release could not be fetched: no answer, or an answer that is not a release")]
    Network,
    #[error("the fetched files could not be written")]
    Write,
    /// Root stopped the fetch process at its deadline; never an exit status.
    #[error("the fetch did not end within 15 minutes, so it was stopped: run again")]
    Late,
}

impl FetchError {
    const ALL: [Self; 5] = [
        Self::NotEnrolled,
        Self::NoRelease,
        Self::Token,
        Self::Network,
        Self::Write,
    ];

    /// The exit status of the fetch process for this error.
    #[must_use]
    pub fn status(self) -> i32 {
        10 + Self::ALL
            .iter()
            .position(|each| *each == self)
            .map_or(9, |at| i32::try_from(at).unwrap_or(9))
    }

    /// The error of an exit status; `Network` for each status that is not one of them.
    #[must_use]
    pub fn of_status(status: i32) -> Self {
        Self::ALL
            .into_iter()
            .find(|each| each.status() == status)
            .unwrap_or(Self::Network)
    }
}

/// Fetches `asked` from `source` into `folder`: the record, its signature, and the program under the
/// name that the record gives it.
///
/// # Errors
/// [`FetchError`] for the first part that does not come.
pub async fn fetch(
    source: &Source,
    home: &Home,
    asked: &UpdateRequest,
    folder: &Path,
) -> Result<(), FetchError> {
    match source {
        Source::Hub => from_hub(home, asked, folder).await,
        Source::ReleaseHost(base) => from_release_host(base, asked, folder).await,
    }
}

async fn from_hub(home: &Home, asked: &UpdateRequest, folder: &Path) -> Result<(), FetchError> {
    let config = home
        .read_config()
        .ok()
        .flatten()
        .ok_or(FetchError::NotEnrolled)?;
    let credential = TokenStore::open(home)
        .load()
        .ok()
        .flatten()
        .ok_or(FetchError::NotEnrolled)?;
    // The token goes only to the hub that it belongs to.
    if config.device.is_nil() || config.hub != credential.hub {
        return Err(FetchError::NotEnrolled);
    }
    KeyStore::sign_for(home, config.device);
    let hub = HubClient::reaching(config.hub.reach(), &home.link_socket(), TIMEOUT)
        .map_err(|_| FetchError::Network)?;
    with_hub(&hub, &credential.token, asked, folder).await
}

/// The two requests of K8 Section 8.3 to `hub` with `token`: the record first, then the file.
///
/// # Errors
/// [`FetchError`] for the first answer that is not a release.
pub async fn with_hub(
    hub: &HubClient,
    token: &DaemonToken,
    asked: &UpdateRequest,
    folder: &Path,
) -> Result<(), FetchError> {
    let record = refused_as(hub.update_record(token, asked).await)?;
    let (record, signature) = record.parts().ok_or(FetchError::Network)?;
    let name = program_name(&record).ok_or(FetchError::Network)?;
    write_whole(&folder.join(RECORD_FILE), &record)?;
    write_whole(&folder.join(SIGNATURE_FILE), signature.as_bytes())?;
    let mut file = Limited::create(&folder.join(name))?;
    let answer = hub
        .update_file(token, asked, &mut |chunk| file.add(chunk))
        .await;
    refused_as(answer)?;
    file.finish()
}

fn refused_as<T>(answer: Answer<T>) -> Result<T, FetchError> {
    match answer {
        Answer::Accepted(value) => Ok(value),
        Answer::Refused(RefusalCode::NoRelease) => Err(FetchError::NoRelease),
        Answer::Refused(RefusalCode::TokenRefused) => Err(FetchError::Token),
        Answer::Refused(_) | Answer::Failed(_) => Err(FetchError::Network),
    }
}

async fn from_release_host(
    base: &Url,
    asked: &UpdateRequest,
    folder: &Path,
) -> Result<(), FetchError> {
    let http = Client::builder()
        .redirect(redirect::Policy::none())
        .no_proxy()
        .timeout(FILE_DEADLINE)
        .build()
        .map_err(|_| FetchError::Network)?;
    let place = base
        .join(&format!("{}/{}/", asked.target, asked.version))
        .map_err(|_| FetchError::Network)?;
    let get = |name: &str, limit: u64, to: PathBuf| {
        let http = http.clone();
        let url = place.join(name);
        async move {
            let url = url.map_err(|_| FetchError::Network)?;
            let mut file = Limited::create(&to)?.at_most(limit);
            let mut answer = http
                .get(url)
                .send()
                .await
                .map_err(|_| FetchError::Network)?;
            if answer.status() != reqwest::StatusCode::OK {
                return Err(FetchError::Network);
            }
            while let Some(chunk) = answer.chunk().await.map_err(|_| FetchError::Network)? {
                if !file.add(&chunk) {
                    return Err(FetchError::Network);
                }
            }
            file.finish()
        }
    };
    let record_path = folder.join(RECORD_FILE);
    get(RECORD_FILE, MAX_RECORD_BYTES as u64, record_path.clone()).await?;
    get(
        SIGNATURE_FILE,
        MAX_SIGNATURE_BYTES as u64,
        folder.join(SIGNATURE_FILE),
    )
    .await?;
    let record = std::fs::read(&record_path).map_err(|_| FetchError::Write)?;
    let name = program_name(&record).ok_or(FetchError::Network)?;
    get(&name, MAX_FILE_BYTES, folder.join(&name)).await
}

/// The name of the file of the program `anima-daemon` in `record`, read with no trust: one plain
/// name of at most 128 bytes. Root checks the signature and the record after this process.
#[must_use]
pub fn program_name(record: &[u8]) -> Option<String> {
    let value: serde_json::Value = serde_json::from_slice(record).ok()?;
    let name = value
        .get("files")?
        .as_array()?
        .iter()
        .find(|file| {
            file.get("program").and_then(|program| program.as_str()) == Some("anima-daemon")
        })?
        .get("name")?
        .as_str()?;
    let plain = !name.is_empty()
        && name.len() <= 128
        && name != "."
        && name != ".."
        && name
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || b"-_.".contains(&byte));
    plain.then(|| name.to_owned())
}

fn write_whole(path: &Path, bytes: &[u8]) -> Result<(), FetchError> {
    let mut file = Limited::create(path)?;
    if !file.add(bytes) {
        return Err(FetchError::Write);
    }
    file.finish()
}

/// A new file that takes at most a limit of bytes.
struct Limited {
    file: File,
    written: u64,
    limit: u64,
    failed: bool,
}

impl Limited {
    fn create(path: &Path) -> Result<Self, FetchError> {
        use std::os::unix::fs::OpenOptionsExt as _;
        let file = std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .mode(0o600)
            .custom_flags(rustix::fs::OFlags::NOFOLLOW.bits().cast_signed())
            .open(path)
            .map_err(|_| FetchError::Write)?;
        Ok(Self {
            file,
            written: 0,
            limit: MAX_FILE_BYTES,
            failed: false,
        })
    }

    const fn at_most(mut self, limit: u64) -> Self {
        self.limit = limit;
        self
    }

    /// Writes `chunk`; `false` stops the read, past the limit or after a failed write.
    fn add(&mut self, chunk: &[u8]) -> bool {
        self.written = self.written.saturating_add(chunk.len() as u64);
        if self.written > self.limit || self.file.write_all(chunk).is_err() {
            self.failed = true;
        }
        !self.failed
    }

    fn finish(self) -> Result<(), FetchError> {
        if self.failed {
            return Err(FetchError::Network);
        }
        self.file.sync_all().map_err(|_| FetchError::Write)
    }
}
