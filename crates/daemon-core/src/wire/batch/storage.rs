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

fn clean(path: &str) -> bool {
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
                    && item
                        .mount
                        .as_deref()
                        .is_none_or(|m| clean(m) && path.starts_with(m))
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
