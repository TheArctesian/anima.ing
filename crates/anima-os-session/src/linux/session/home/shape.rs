//! The home of one server, schema 1. The client makes the same shape from the reads of the hub
//! (`apps/client/src/lib/server-home/home.ts`), so a member changes in both or in neither.
use super::{backups::Copies, part::Part};
use serde::Serialize;

pub const SCHEMA: u8 = 1;
pub const MOST_APPS: usize = 64;
pub const MOST_DRIVES: usize = 32;
pub const MOST_JOBS: usize = 32;

#[derive(Serialize)]
#[cfg_attr(test, derive(serde::Deserialize))]
#[serde(rename_all = "camelCase")]
pub struct Home {
    pub schema: u8,
    pub sampled_at: u64,
    pub host: String,
    pub health: Part<Health>,
    pub needs_you: Part<Needs>,
    #[serde(flatten)]
    pub parts: Parts,
}

/// The parts that are read; `health` and `needsYou` are worked out from them.
#[derive(Clone, Serialize)]
#[cfg_attr(test, derive(serde::Deserialize))]
pub struct Parts {
    pub readings: Part<Readings>,
    pub apps: Part<Apps>,
    pub drives: Part<Drives>,
    pub agents: Part<Agents>,
    pub jobs: Part<Jobs>,
    pub updates: Part<Updates>,
    pub work: Part<Work>,
    pub backups: Part<Copies>,
}

/// In rising order, so that the worst of two is the larger.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[cfg_attr(test, derive(serde::Deserialize))]
#[serde(rename_all = "kebab-case")]
pub enum Level {
    Ok,
    Unknown,
    Attention,
    Problem,
}

#[derive(Clone, Debug, Serialize)]
#[cfg_attr(test, derive(serde::Deserialize))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Health {
    pub level: Level,
    /// The needs that lower the level.
    pub reasons: Vec<String>,
    /// What the level does not cover.
    pub not_checked: Vec<String>,
}

/// In the order of the list: the worst first.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[cfg_attr(test, derive(serde::Deserialize))]
#[serde(rename_all = "kebab-case")]
pub enum Severity {
    Problem,
    Warning,
    Info,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(serde::Deserialize))]
#[serde(rename_all = "kebab-case")]
pub enum Page {
    Apps,
    Drives,
    Agents,
    Updates,
    Jobs,
    Backups,
}

#[derive(Clone, Debug, Serialize)]
#[cfg_attr(test, derive(serde::Deserialize))]
#[serde(deny_unknown_fields)]
pub struct Need {
    pub id: String,
    pub severity: Severity,
    pub page: Page,
    pub count: usize,
}

#[derive(Clone, Debug, Serialize)]
#[cfg_attr(test, derive(serde::Deserialize))]
#[serde(deny_unknown_fields)]
pub struct Needs {
    pub items: Vec<Need>,
    pub more: usize,
    /// False when a part was not read, so an empty list does not mean that nothing needs a person.
    pub complete: bool,
}

#[derive(Clone, Debug, Serialize)]
#[cfg_attr(test, derive(serde::Deserialize))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Readings {
    pub cpu: Option<f64>,
    pub memory_percent: Option<f64>,
    pub memory_used: Option<u64>,
    pub memory_total: Option<u64>,
    pub uptime: Option<u64>,
}

/// In the order of the list: the applications in trouble first.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[cfg_attr(test, derive(serde::Deserialize))]
#[serde(rename_all = "kebab-case")]
pub enum AppState {
    Failing,
    Unhealthy,
    PartlyRunning,
    Unknown,
    Paused,
    Stopped,
    Running,
}

#[derive(Clone, Debug, Serialize)]
#[cfg_attr(test, derive(serde::Deserialize))]
#[serde(deny_unknown_fields)]
pub struct App {
    pub id: String,
    pub name: String,
    pub state: AppState,
}

#[derive(Clone, Debug, Serialize)]
#[cfg_attr(test, derive(serde::Deserialize))]
#[serde(deny_unknown_fields)]
pub struct Apps {
    pub running: usize,
    pub stopped: usize,
    pub unhealthy: usize,
    pub unknown: usize,
    pub items: Vec<App>,
    pub more: usize,
}

#[derive(Clone, Debug, Default, serde::Deserialize, Serialize)]
pub struct Space {
    pub used: Option<u64>,
    pub available: Option<u64>,
    pub total: Option<u64>,
}

/// In the order of the list: the drives in trouble first.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, serde::Deserialize, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum DiskHealth {
    Missing,
    Replace,
    Watch,
    Unknown,
    Good,
}

#[derive(Clone, Debug, Serialize)]
#[cfg_attr(test, derive(serde::Deserialize))]
#[serde(deny_unknown_fields)]
pub struct Disk {
    pub name: String,
    pub kind: Option<String>,
    pub bytes: Option<u64>,
    pub mounted: bool,
    pub health: DiskHealth,
    pub temperature: Option<i64>,
}

/// In the order of the list: what is not there first.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[cfg_attr(test, derive(serde::Deserialize))]
#[serde(rename_all = "kebab-case")]
pub enum VolumeState {
    NotMounted,
    Unknown,
    Mounted,
}

#[derive(Clone, Debug, Serialize)]
#[cfg_attr(test, derive(serde::Deserialize))]
#[serde(deny_unknown_fields)]
pub struct Volume {
    pub name: String,
    pub state: VolumeState,
    pub space: Space,
}

#[derive(Clone, Debug, Serialize)]
#[cfg_attr(test, derive(serde::Deserialize))]
#[serde(deny_unknown_fields)]
pub struct Drives {
    pub system: Space,
    /// Null when the volumes of the machine could not be read.
    pub volumes: Option<Vec<Volume>>,
    pub disks: Vec<Disk>,
    pub more: usize,
}

#[derive(Clone, Debug, Serialize)]
#[cfg_attr(test, derive(serde::Deserialize))]
#[serde(deny_unknown_fields)]
pub struct Agents {
    pub working: usize,
    pub waiting: usize,
    /// False when a count is only the least that there can be.
    pub complete: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(serde::Deserialize))]
#[serde(rename_all = "kebab-case")]
pub enum JobState {
    Queued,
    Running,
    Waiting,
    Failed,
    Interrupted,
}

#[derive(Clone, Debug, Serialize)]
#[cfg_attr(test, derive(serde::Deserialize))]
#[serde(deny_unknown_fields)]
pub struct Job {
    pub id: String,
    pub kind: String,
    pub subject: Option<String>,
    pub state: JobState,
    pub step: Option<String>,
    pub percent: Option<f64>,
    pub since: Option<u64>,
}

#[derive(Clone, Copy, Debug, Serialize)]
#[cfg_attr(test, derive(serde::Deserialize))]
#[serde(rename_all = "kebab-case")]
pub enum Scope {
    Machine,
}

#[derive(Clone, Debug, Serialize)]
#[cfg_attr(test, derive(serde::Deserialize))]
#[serde(deny_unknown_fields)]
pub struct Jobs {
    pub active: Vec<Job>,
    pub attention: Vec<Job>,
    pub more: usize,
    pub scope: Scope,
    pub complete: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(serde::Deserialize))]
#[serde(rename_all = "kebab-case")]
pub enum Boot {
    Current,
    /// The machine went back to the system before the update.
    Fallback,
    Unknown,
}

#[derive(Clone, Debug, Serialize)]
#[cfg_attr(test, derive(serde::Deserialize))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Updates {
    pub installed: Option<String>,
    pub staged: Option<String>,
    pub checked_at: Option<u64>,
    pub boot: Boot,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(serde::Deserialize))]
#[serde(rename_all = "kebab-case")]
pub enum Admission {
    Open,
    Held,
}

#[derive(Clone, Debug, Serialize)]
#[cfg_attr(test, derive(serde::Deserialize))]
#[serde(deny_unknown_fields)]
pub struct Work {
    pub admission: Admission,
}

/// Text from a record, a label or a drive: without the characters that change how it is shown,
/// and not longer than `most` characters.
pub fn plain(text: &str, most: usize) -> Option<String> {
    let misleads = |character: char| {
        character.is_control()
            || matches!(character, '\u{200e}' | '\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}')
    };
    let kept: String = text
        .trim()
        .chars()
        .filter(|character| !misleads(*character))
        .take(most)
        .collect();
    (!kept.is_empty()).then_some(kept)
}
