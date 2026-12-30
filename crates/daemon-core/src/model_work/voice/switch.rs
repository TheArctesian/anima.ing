//! The file `voice-models` (Section 2): what a person agreed to at the machine. The hub cannot read or write it.

use serde::{Deserialize, Serialize};
use uuid::Uuid;

pub const FILE: &str = "voice-models";
pub const MAX_BYTES: usize = 16 << 10;
const VERSION: u8 = 1;
const MAX_FILES: usize = 16;

/// One file of a copy, exactly as the person agreed to it.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct AgreedFile {
    pub name: String,
    pub size_bytes: u64,
    pub sha256: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Agreed {
    pub copy: Uuid,
    pub files: Vec<AgreedFile>,
}

impl Agreed {
    fn holds(&self) -> bool {
        let hash = |text: &str| {
            text.len() == 64
                && text
                    .bytes()
                    .all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f'))
        };
        let plain = |name: &str| {
            !name.is_empty()
                && name.len() <= 255
                && name != "."
                && name != ".."
                && !name.contains(['/', '\\', '\0'])
        };
        (1..=MAX_FILES).contains(&self.files.len())
            && self.files.is_sorted_by(|a, b| a.name < b.name)
            && self
                .files
                .iter()
                .all(|file| plain(&file.name) && file.size_bytes > 0 && hash(&file.sha256))
    }
}

/// The switch and the copies of this machine.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Switch {
    version: u8,
    pub on: bool,
    pub speech: Option<Agreed>,
    pub choice: Option<Agreed>,
}

impl Switch {
    #[must_use]
    pub const fn on(speech: Option<Agreed>, choice: Option<Agreed>) -> Self {
        Self {
            version: VERSION,
            on: true,
            speech,
            choice,
        }
    }

    #[must_use]
    pub const fn off() -> Self {
        Self {
            version: VERSION,
            on: false,
            speech: None,
            choice: None,
        }
    }

    /// `None` for a file that the contract does not permit, which means off.
    #[must_use]
    pub fn read(bytes: &[u8]) -> Option<Self> {
        serde_json::from_slice::<Self>(bytes)
            .ok()
            .filter(Self::holds)
    }

    #[must_use]
    pub fn holds(&self) -> bool {
        self.version == VERSION
            && (!self.on || self.speech.is_some() || self.choice.is_some())
            && [&self.speech, &self.choice]
                .into_iter()
                .flatten()
                .all(Agreed::holds)
    }
}
