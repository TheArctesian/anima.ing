//! The check of the files of a copy before each `model_load` (K11 Section 2.2, SEC-C-008). The reads are bounded
//! here, in the caller of the pure check (SF-373): at most `MAX_CONFIG_BYTES` of each checked JSON file, and the
//! length of `chat_template.jinja` from its metadata, with no read of it.

use std::fs::File;
use std::io::Read;
use std::path::Path;

use daemon_core::model_work::cause::Cause;
use daemon_core::model_work::files::code::{CHECKED_JSON, CopyFiles, MAX_CONFIG_BYTES, check_copy};
use daemon_core::model_work::names::Runtime;
use rustix::fs::{Mode, OFlags};

const TEMPLATE: &str = "chat_template.jinja";
const INDEX: &str = ".safetensors.index.json";

/// Reads the files of the copy in `folder` that the check needs, then checks them for `runtime`.
///
/// # Errors
/// `file_rejected` for a checked file that is too large, is not a regular file or does not read; `remote_code` and
/// `file_rejected` of `check_copy`.
pub fn check(folder: &Path, runtime: Runtime) -> Result<(), Cause> {
    let entries = std::fs::read_dir(folder).map_err(|_| Cause::CopyNotReady)?;
    let mut json: Vec<(String, Vec<u8>)> = Vec::new();
    let mut template_file = None;
    for entry in entries {
        let name = entry
            .map_err(|_| Cause::FileRejected)?
            .file_name()
            .into_string()
            .map_err(|_| Cause::FileRejected)?;
        if name == TEMPLATE {
            template_file = Some(open(&folder.join(&name))?.1);
        } else if CHECKED_JSON.contains(&name.as_str()) || is_index(&name) {
            json.push((name.clone(), read(&folder.join(&name))?));
        }
    }
    let named: Vec<(&str, &[u8])> = json
        .iter()
        .map(|(name, bytes)| (name.as_str(), bytes.as_slice()))
        .collect();
    check_copy(
        runtime,
        &CopyFiles {
            json: &named,
            template_file,
        },
    )
}

fn is_index(name: &str) -> bool {
    name.len() > INDEX.len() && name.ends_with(INDEX)
}

/// Opens a regular file with no link followed, and gives its length.
pub(in crate::model) fn open(path: &Path) -> Result<(File, u64), Cause> {
    let flags = OFlags::RDONLY | OFlags::NOFOLLOW | OFlags::NONBLOCK | OFlags::CLOEXEC;
    let file =
        File::from(rustix::fs::open(path, flags, Mode::empty()).map_err(|_| Cause::FileRejected)?);
    let meta = file.metadata().map_err(|_| Cause::FileRejected)?;
    if meta.is_file() {
        Ok((file, meta.len()))
    } else {
        Err(Cause::FileRejected)
    }
}

/// The start of a model file, which has the metadata that the daemon reads.
pub(in crate::model) fn prefix(path: &Path) -> Option<Vec<u8>> {
    let (file, _) = open(path).ok()?;
    let mut bytes = Vec::new();
    file.take(256 << 10).read_to_end(&mut bytes).ok()?;
    Some(bytes)
}

/// Reads at most one byte more than `MAX_CONFIG_BYTES`, so that a file that grew after its metadata fails the check.
fn read(path: &Path) -> Result<Vec<u8>, Cause> {
    let (file, length) = open(path)?;
    let max = u64::try_from(MAX_CONFIG_BYTES).unwrap_or(u64::MAX);
    if length > max {
        return Err(Cause::FileRejected);
    }
    let mut bytes = Vec::new();
    file.take(max + 1)
        .read_to_end(&mut bytes)
        .map_err(|_| Cause::FileRejected)?;
    Ok(bytes)
}

use daemon_core::model_work::router::model_files;
use std::path::PathBuf;
use uuid::Uuid;
impl super::Loads {
    /// The model file and the projector of a pulled copy.
    pub(super) fn files_of(&self, copy: Uuid) -> Result<(PathBuf, Option<PathBuf>), Cause> {
        let folder = self.folders.models.join("copies").join(copy.to_string());
        let Ok(entries) = std::fs::read_dir(&folder) else {
            // TODO(L1-16 follow-up, MW-P15): a found copy reaches a router only by a path, which Section 2.3
            // does not permit, so this version does not load it.
            let found = crate::model::found::record::read(&self.folders.state, copy).is_ok();
            return Err(if found {
                Cause::CopyNotReady
            } else {
                Cause::CopyUnknown
            });
        };
        let names: Vec<String> = entries
            .filter_map(Result::ok)
            .filter(|entry| entry.file_type().is_ok_and(|kind| kind.is_file()))
            .filter_map(|entry| entry.file_name().into_string().ok())
            .collect();
        let (model, projector) = model_files(&names).ok_or(Cause::CopyNotReady)?;
        Ok((folder.join(model), projector.map(|name| folder.join(name))))
    }
}
