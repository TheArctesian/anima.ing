//! The four files of a transducer (`onnx_transducer`), checked before the library reads them.

use std::fs::File;
use std::path::{Path, PathBuf};

use crate::onnx;

pub const NETWORKS: [&str; 3] = ["encoder.int8.onnx", "decoder.int8.onnx", "joiner.int8.onnx"];
pub const TOKENS: &str = "tokens.txt";
const MAX_TOKENS_BYTES: u64 = 4 << 20;

/// A folder whose files passed the checks.
#[derive(Debug)]
pub struct Model {
    folder: PathBuf,
}

#[derive(Debug, thiserror::Error)]
pub enum ModelError {
    #[error("the folder of the model does not have exactly its four files")]
    Files,
    #[error("a file of the model did not read: {0}")]
    Read(#[from] std::io::Error),
    #[error("tokens.txt is too large")]
    Tokens,
    #[error("{name}: {reason}")]
    Network {
        name: &'static str,
        reason: onnx::Refused,
    },
}

impl Model {
    /// # Errors
    /// [`ModelError`] for a missing or an extra file, a link, and a network that needs more than its own file.
    pub fn open(folder: &Path) -> Result<Self, ModelError> {
        let mut names = Vec::new();
        for entry in std::fs::read_dir(folder)? {
            let entry = entry?;
            if !entry.file_type()?.is_file() {
                return Err(ModelError::Files);
            }
            names.push(entry.file_name());
        }
        names.sort_unstable();
        let mut wanted: Vec<_> = NETWORKS.into_iter().chain([TOKENS]).collect();
        wanted.sort_unstable();
        if names != wanted {
            return Err(ModelError::Files);
        }
        if std::fs::metadata(folder.join(TOKENS))?.len() > MAX_TOKENS_BYTES {
            return Err(ModelError::Tokens);
        }
        for name in NETWORKS {
            onnx::check(File::open(folder.join(name))?)
                .map_err(|reason| ModelError::Network { name, reason })?;
        }
        Ok(Self {
            folder: folder.to_owned(),
        })
    }

    #[must_use]
    pub fn file(&self, name: &str) -> PathBuf {
        self.folder.join(name)
    }
}

#[cfg(test)]
mod tests;
