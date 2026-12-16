//! The `model` member of a work result and the progress of a pull (K11 Sections 3 and 8).

use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::WorkResult;

impl WorkResult {
    /// Optional, scoped to a model report on the machine that measured it.
    #[must_use]
    pub fn bandwidth(&self) -> Option<Bandwidth> {
        match &self.model {
            Some(ModelOutcome::State(state)) => state.bandwidth,
            _ => None,
        }
    }

    /// The copy that the item changed; `None` for the state of `model_report`.
    #[must_use]
    pub fn copy(&self) -> Option<&CopyOutcome> {
        match &self.model {
            Some(ModelOutcome::Copy(copy)) => Some(copy),
            _ => None,
        }
    }

    /// The found models of a `model_report` (K11 Section 8); `None` for each other result.
    #[must_use]
    pub fn found(&self) -> Option<&[FoundEntry]> {
        match &self.model {
            Some(ModelOutcome::State(state)) => Some(&state.found),
            _ => None,
        }
    }

    /// The copies that each server holds, of a `model_report` (K11 Section 11.1); `None` for each other result.
    #[must_use]
    pub fn servers(&self) -> Option<&[ServerLoads]> {
        match &self.model {
            Some(ModelOutcome::State(state)) => Some(&state.servers),
            _ => None,
        }
    }
}

/// The `model` member of a result: a copy outcome (K11 Section 3), or the model state that
/// `model_report` gives (Section 8), of which the hub keeps only the time and `found`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ModelOutcome {
    Copy(CopyOutcome),
    State(ModelState),
}

/// The model state of `model_report` as the hub keeps it (K11 Section 8): the time, `found`, and the
/// copies that each server holds (Section 11.1).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ModelState {
    pub at: String,
    #[serde(default)]
    pub found: Vec<FoundEntry>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub servers: Vec<ServerLoads>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bandwidth: Option<Bandwidth>,
}

/// A bounded local measurement. A memory-only sample is valid. The disk
/// measurement is meaningful only when accompanied by actual physical reads.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Bandwidth {
    /// Unix seconds on the measuring device.
    pub measured_at: i64,
    pub memory_bytes_per_second: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub disk_bytes_per_second: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub physical_read_bytes: Option<u64>,
}

impl Bandwidth {
    #[must_use]
    pub fn fresh(&self, now: i64) -> bool {
        self.measured_at > 0
            && (0..86_400).contains(&now.saturating_sub(self.measured_at))
            && (16 << 20..=1 << 40).contains(&self.memory_bytes_per_second)
            && match (self.disk_bytes_per_second, self.physical_read_bytes) {
                (Some(rate), Some(bytes)) => {
                    (1 << 20..=64 << 30).contains(&rate) && (8 << 20..=16 << 20).contains(&bytes)
                }
                (None, None) => true,
                _ => false,
            }
    }
}

/// The copies that one server holds in memory (K11 Section 11.1, `servers[].models`); the hub keeps
/// no other member of a server here.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ServerLoads {
    pub server: Uuid,
    #[serde(default)]
    pub models: Vec<LoadEntry>,
}

/// One copy that a server holds (K11 Section 11.1).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LoadEntry {
    pub copy: Uuid,
    /// `loading`, `ready`, `active` or `unloading`.
    pub state: String,
    pub reserved_bytes: u64,
    pub idle_seconds: u32,
    pub pinned: bool,
    pub used_seconds_ago: u64,
}

/// A model that a different program keeps on the machine (K11 Sections 2.3 and 8): its key,
/// never a path.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct FoundEntry {
    pub found: String,
    pub tool: String,
    pub name: String,
    pub format: String,
    pub files: u32,
    pub bytes: u64,
    pub usable: bool,
}

/// The size and the SHA-256 of a file that `copy_adopt` read (K11 Section 3).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FileHash {
    pub size_bytes: u64,
    pub sha256: String,
}

/// The `model` member of the result of a model item (K11 Section 3): the copy, its state of
/// K11 Section 11, its bytes and its file count. Codes and numbers only.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CopyOutcome {
    pub copy: Uuid,
    pub copy_state: String,
    pub bytes: u64,
    pub files: u32,
    /// Only `copy_adopt`: what the daemon read of each file (K11 Section 3).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub file_hashes: Vec<FileHash>,
}

/// The progress of a running `model_pull` (K11 Section 3, PULL-007). The hub computes the
/// time to completion.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Progress {
    pub bytes: u64,
    pub total_bytes: u64,
    pub bytes_per_second: u64,
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn old_reports_omit_bandwidth_and_fresh_samples_need_physical_disk_proof() {
        let old = json!({"at":"2026-12-15T00:00:00Z","found":[]});
        let mut report: ModelState = serde_json::from_value(old.clone()).unwrap();
        assert_eq!(report.bandwidth, None);
        assert_eq!(serde_json::to_value(&report).unwrap(), old);
        let mut sample = Bandwidth {
            measured_at: 1_000,
            memory_bytes_per_second: 12 << 30,
            disk_bytes_per_second: None,
            physical_read_bytes: None,
        };
        assert!(sample.fresh(1_000));
        assert!(!sample.fresh(999));
        assert!(!sample.fresh(87_400));
        sample.disk_bytes_per_second = Some(2 << 30);
        assert!(!sample.fresh(1_001));
        sample.physical_read_bytes = Some(512);
        assert!(!sample.fresh(1_001));
        sample.physical_read_bytes = Some(8 << 20);
        assert!(sample.fresh(1_001));
        report.bandwidth = Some(sample);
        let value = serde_json::to_value(&report).unwrap();
        assert_eq!(value["bandwidth"]["measuredAt"], 1_000);
        assert_eq!(serde_json::from_value::<ModelState>(value).unwrap(), report);
    }
}
