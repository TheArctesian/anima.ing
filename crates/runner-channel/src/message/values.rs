//! The values that the messages of both directions share (K12 Section 5). Each text is checked
//! when it is parsed: a version or a cause is a short word, never free text.

use serde::{Deserialize, Deserializer, Serialize, de::Error as _};

/// An agent program (K1 `AgentThreadLaunchProgram`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Program {
    ClaudeCode,
    Codex,
}

impl Program {
    pub const ALL: [Self; 2] = [Self::ClaudeCode, Self::Codex];

    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::ClaudeCode => "claude_code",
            Self::Codex => "codex",
        }
    }
}

/// What the runner found of its route out (K12 Section 2.4).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Egress {
    Restricted,
    Open,
    Unknown,
}

/// The states of a run (K10 Section 7).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RunState {
    Preparing,
    Running,
    Finishing,
    Done,
    Failed,
    Stopped,
    Refused,
}

/// Why the hub stops a run (K12 Section 5.1).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StopReason {
    Operator,
    BotStopped,
    SignInRemoved,
    Update,
    Expired,
}

/// What became of an install (K12 Section 6).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum InstallOutcome {
    Installed,
    Present,
    Failed,
}

/// What the hub did with a refresh (K12 Section 8.2).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RefreshOutcome {
    Kept,
    Stale,
    Refused,
}

/// The kind of a run (K12 Section 5.4).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RunKind {
    BotRun,
    Worker,
    Session,
    /// A test of an account (THR-347): one fixed prompt, no project and no thread.
    Check,
}

/// What a clean-up did with one thing of a run (K12 Section 7.6).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Cleaned {
    Deleted,
    Failed,
}

/// The figures of the runner (K12 Section 5.3): numbers only, never a path or a name.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Limits {
    pub memory_mib: u64,
    pub processors: f64,
    pub host_memory_mib: u64,
    pub host_processors: u32,
    pub free_disk_mib: u64,
}

impl Limits {
    /// Whether each figure is in a range that a machine can have.
    #[must_use]
    pub fn plausible(&self) -> bool {
        const LARGEST_MIB: u64 = 1 << 40;
        self.processors.is_finite()
            && (0.0..=4096.0).contains(&self.processors)
            && self.host_processors <= 4096
            && [self.memory_mib, self.host_memory_mib, self.free_disk_mib]
                .iter()
                .all(|figure| *figure <= LARGEST_MIB)
    }
}

/// A fixed code: a cause, an outcome or a mode. Lower-case letters, digits and `_`, 1 to 64.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize)]
pub struct Code(String);

impl Code {
    /// The code, or `None` when `text` is not a plain code.
    #[must_use]
    pub fn new(text: &str) -> Option<Self> {
        let plain = (1..=64).contains(&text.len())
            && text
                .bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_');
        plain.then(|| Self(text.to_owned()))
    }

    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl<'de> Deserialize<'de> for Code {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let text = String::deserialize(deserializer)?;
        Self::new(&text).ok_or_else(|| D::Error::custom("not a code"))
    }
}

/// A version: letters, digits, `.`, `+` and `-`, 1 to 64, not starting with `.`.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize)]
pub struct Version(String);

impl Version {
    #[must_use]
    pub fn new(text: &str) -> Option<Self> {
        let plain = (1..=64).contains(&text.len())
            && !text.starts_with('.')
            && text
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b".+-".contains(&b));
        plain.then(|| Self(text.to_owned()))
    }

    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl<'de> Deserialize<'de> for Version {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let text = String::deserialize(deserializer)?;
        Self::new(&text).ok_or_else(|| D::Error::custom("not a version"))
    }
}

/// One program and the version of the catalogue of the runner, or of its install.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProgramVersion {
    pub program: Program,
    pub version: Version,
}
