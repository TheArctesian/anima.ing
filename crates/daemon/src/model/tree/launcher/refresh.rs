//! The only automatic source for the signed Linux launcher list (R-480).
//! A private staging pair lets the daemon complete an interrupted two-file update.
//! The launcher independently verifies the actual list and open program on each start.
use crate::{
    config::home::Home,
    model::{folders, machine_files},
    runtime::model_work::switch_on,
};
use model_launcher::{list, updater_key};
use std::path::{Path, PathBuf};
use std::time::Duration;
use tokio::sync::watch;

const ROOT: &str = "https://releases.anima.ing/runtimes";
const PENDING: &str = "runtime-list-pending";
const SIGNATURE_BYTES: usize = 4096;
const DAILY: Duration = Duration::from_secs(86_400);
const RETRY: Duration = Duration::from_secs(900);

struct Pair {
    sequence: u64,
    bytes: Vec<u8>,
    signature: Vec<u8>,
}

impl Pair {
    fn checked(bytes: Vec<u8>, signature: Vec<u8>) -> Option<Self> {
        let key = updater_key()?;
        let signed = list::read_signed(&bytes, std::str::from_utf8(&signature).ok()?, &key).ok()?;
        Some(Self {
            sequence: signed.sequence,
            bytes,
            signature,
        })
    }

    fn read(state: &Path, folder: &str) -> Option<Self> {
        let bytes =
            folders::read_private(state, folder, list::FILE, list::MAX_BYTES as u64).ok()?;
        let signature =
            folders::read_private(state, folder, list::SIGNATURE_FILE, SIGNATURE_BYTES as u64)
                .ok()?;
        Self::checked(bytes, signature)
    }

    fn write(&self, state: &Path, folder: &str) -> std::io::Result<()> {
        folders::write_private(state, folder, list::FILE, &self.bytes)?;
        folders::write_private(state, folder, list::SIGNATURE_FILE, &self.signature)
    }
}

fn retain(state: &Path, kept: Option<&Pair>, next: &Pair) -> std::io::Result<bool> {
    if let Some(old) = kept
        && old.sequence >= next.sequence
    {
        return Ok(old.sequence == next.sequence && old.bytes == next.bytes);
    }
    next.write(state, PENDING)?;
    next.write(state, "")?;
    Ok(true)
}

fn recover(state: &Path) -> std::io::Result<Option<Pair>> {
    let current = Pair::read(state, "");
    let Some(pending) = Pair::read(state, PENDING) else {
        return Ok(current);
    };
    if current
        .as_ref()
        .is_some_and(|old| old.sequence >= pending.sequence)
    {
        return Ok(current);
    }
    pending.write(state, "")?;
    Ok(Some(pending))
}

async fn get(client: &reqwest::Client, name: &str, limit: usize) -> Option<Vec<u8>> {
    let mut response = client.get(format!("{ROOT}/{name}")).send().await.ok()?;
    if response.status() != reqwest::StatusCode::OK {
        return None;
    }
    let mut bytes = Vec::new();
    while let Some(chunk) = response.chunk().await.ok()? {
        if chunk.len() > limit.checked_sub(bytes.len())? {
            return None;
        }
        bytes.extend_from_slice(&chunk);
    }
    Some(bytes)
}

async fn download() -> Option<Pair> {
    let client = reqwest::Client::builder()
        .https_only(true)
        .no_proxy()
        .redirect(reqwest::redirect::Policy::none())
        .timeout(Duration::from_secs(8))
        .build()
        .ok()?;
    let (bytes, signature) = tokio::join!(
        get(&client, list::FILE, list::MAX_BYTES),
        get(&client, list::SIGNATURE_FILE, SIGNATURE_BYTES)
    );
    Pair::checked(bytes?, signature?)
}

async fn update(state: &Path, home: &Home) -> Duration {
    if !switch_on(home) || !machine_files::settings(home.dir()).is_ok_and(|s| !s.sandbox) {
        return Duration::from_secs(30);
    }
    let Ok(kept) = recover(state) else {
        return RETRY;
    };
    if let Some(next) = download().await
        && retain(state, kept.as_ref(), &next).unwrap_or(false)
    {
        return DAILY;
    }
    tracing::warn!(
        offline_copy = kept.is_some(),
        "No verified launcher list update"
    );
    RETRY
}

pub(crate) fn refresh(state: PathBuf, home: Home, mut halt: watch::Receiver<bool>) {
    if !super::is_used() {
        return;
    }
    tokio::spawn(async move {
        let run = async {
            loop {
                tokio::time::sleep(update(&state, &home).await).await;
            }
        };
        tokio::select! {
            _ = halt.changed() => {},
            () = run => {},
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::fs::PermissionsExt as _;

    #[test]
    fn an_unsigned_release_input_is_never_a_launcher_grant() {
        let bytes = include_bytes!("../../../../../../release/runtime-list.json");
        let parsed: list::RuntimeList = serde_json::from_slice(bytes).unwrap();
        assert!(parsed.sequence > 0);
        let catalog = daemon_core::model_work::releases::catalog::defaults();
        for source in catalog.sources.iter().filter(|entry| entry.os == "linux") {
            assert!(parsed.runtimes.iter().any(|entry| entry.os == source.os
                && entry.architecture == source.architecture
                && entry.version == source.version
                && entry.backend == source.backend
                && entry.program == source.program
                && entry.runtime == source.runtime
                && entry.sha256.len() == 64));
        }
        assert!(Pair::checked(bytes.to_vec(), b"unsigned".to_vec()).is_none());
    }

    #[test]
    fn a_download_cannot_replace_the_kept_list_with_an_older_or_changed_sequence() {
        let root = tempfile::tempdir().unwrap();
        let pair = |sequence, byte| Pair {
            sequence,
            bytes: vec![byte],
            signature: vec![0],
        };
        let old = pair(2, 1);
        assert!(!retain(root.path(), Some(&old), &pair(1, 2)).unwrap());
        assert!(!retain(root.path(), Some(&old), &pair(2, 2)).unwrap());
        assert!(!root.path().join(list::FILE).exists());
        assert!(retain(root.path(), Some(&old), &pair(3, 2)).unwrap());
        for name in [list::FILE, list::SIGNATURE_FILE] {
            let mode = root
                .path()
                .join(name)
                .metadata()
                .unwrap()
                .permissions()
                .mode();
            assert_eq!(mode & 0o777, 0o600);
        }
        assert!(recover(root.path()).unwrap().is_none());
    }
}
