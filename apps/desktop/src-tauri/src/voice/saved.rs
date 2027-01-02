//! The choice of the person. A missing or unreadable file is the default: off.

use std::{fs, io, path::Path};

use serde::{Deserialize, Serialize};

const FILE: &str = "voice-control.json";

/// VOC-001: Option and Space first; the person can change it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TalkKey {
    #[default]
    OptionSpace,
    RightCommand,
    F5,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Choice {
    pub talk: bool,
    pub key: TalkKey,
}

impl Choice {
    /// The same key with voice off, or `None` when it is off now.
    pub fn silenced(self) -> Option<Self> {
        self.talk.then_some(Self {
            talk: false,
            ..self
        })
    }
}

pub fn load(folder: &Path) -> Choice {
    fs::read(folder.join(FILE))
        .ok()
        .and_then(|bytes| serde_json::from_slice(&bytes).ok())
        .unwrap_or_default()
}

/// Written beside the file, then moved over it, so a failure leaves the old one.
///
/// # Errors
/// The I/O error of the folder, the write or the move.
pub fn save(folder: &Path, choice: Choice) -> io::Result<()> {
    fs::create_dir_all(folder)?;
    let draft = folder.join(format!("{FILE}.new"));
    fs::write(&draft, serde_json::to_vec(&choice)?)?;
    fs::rename(draft, folder.join(FILE))
}
