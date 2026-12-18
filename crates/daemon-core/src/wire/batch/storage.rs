//! A complete, short-lived storage observation (K8, MET-037).
use chrono::{DateTime, TimeDelta, Utc};
use serde::{Deserialize, Serialize};

#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StorageReport {
    pub sampled_at: DateTime<Utc>,
    pub folders: Vec<FolderMeasurement>,
    pub docker_mount: Option<String>,
}

/// Only identifiers of device-discovered folders can be selected.
#[must_use]
pub fn folder_id(path: &str) -> String {
    use sha2::{Digest as _, Sha256};
    use std::fmt::Write as _;
    let mut id = String::with_capacity(64);
    for byte in Sha256::digest(path.as_bytes()) {
        let _ = write!(id, "{byte:02x}");
    }
    id
}

/// None selects automatic discovery, an empty list switches off all walks.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct FolderPolicy {
    pub selected: Option<Vec<String>>,
    /// Hashes of successive directory prefixes for restoring a lost device index.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub recovery: Vec<Vec<String>>,
}

impl FolderPolicy {
    #[must_use]
    pub fn valid(&self) -> bool {
        self.recovery.len() <= 10
            && self.recovery.iter().all(|chain| {
                chain.len() <= 64
                    && chain.last().is_some_and(|id| {
                        self.selected.as_ref().is_some_and(|ids| ids.contains(id))
                    })
                    && chain
                        .iter()
                        .all(|id| id.len() == 64 && id.bytes().all(|b| b.is_ascii_hexdigit()))
            })
            && self.selected.as_ref().is_none_or(|ids| {
                ids.len() <= 10
                    && ids.iter().enumerate().all(|(i, id)| {
                        id.len() == 64
                            && id
                                .bytes()
                                .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase())
                            && !ids[..i].contains(id)
                    })
            })
    }

    #[must_use]
    pub fn enabled(&self, path: &str) -> bool {
        self.selected
            .as_ref()
            .is_none_or(|ids| ids.contains(&folder_id(path)))
    }
}

impl std::fmt::Debug for StorageReport {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("StorageReport")
            .field("count", &self.folders.len())
            .finish_non_exhaustive()
    }
}

#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FolderMeasurement {
    pub path: String,
    pub mount: Option<String>,
    pub bytes: Option<u64>,
}

pub(super) fn clean(path: &str) -> bool {
    path == "/"
        || (path.len() <= 1024
            && path.starts_with('/')
            && !path.chars().any(char::is_control)
            && path
                .split('/')
                .skip(1)
                .all(|part| !matches!(part, "" | "." | "..")))
}

impl StorageReport {
    #[must_use]
    pub fn valid(&self, now: DateTime<Utc>) -> bool {
        now - self.sampled_at < TimeDelta::minutes(30)
            && self.sampled_at - now <= TimeDelta::seconds(60)
            && self.docker_mount.as_deref().is_none_or(clean)
            && self.folders.len() <= 10
            && self.folders.iter().enumerate().all(|(i, item)| {
                let path = std::path::Path::new(&item.path);
                clean(&item.path)
                    && item.path != "/"
                    && item.mount.as_deref().is_none_or(|m| {
                        clean(m) && (path.starts_with(m) || m == "/System/Volumes/Data")
                    })
                    && item
                        .bytes
                        .is_none_or(|b| item.mount.is_some() && b <= 1 << 53)
                    && self.folders[..i].iter().all(|other| {
                        !path.starts_with(&other.path)
                            && !std::path::Path::new(&other.path).starts_with(path)
                    })
            })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn workspace_report_requires_distinct_roots_and_fresh_mount_evidence() {
        let now = Utc::now();
        let folder = |name: &str| FolderMeasurement {
            path: name.to_owned(),
            mount: Some("/data".into()),
            bytes: Some(3),
        };
        let mut report = StorageReport {
            sampled_at: now,
            docker_mount: None,
            folders: vec![folder("/data/a")],
        };
        assert!(report.valid(now));
        assert!(!report.valid(now + TimeDelta::minutes(30)));
        for path in ["/data/../key", "/data/a", "/data/a/nested", "/other"] {
            report.folders.truncate(1);
            report.folders.push(folder(path));
            assert!(!report.valid(now));
        }
    }
}
