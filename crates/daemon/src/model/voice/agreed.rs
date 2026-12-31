//! The files of a copy against those that a person agreed to (VOC-022).

use std::io::Read as _;
use std::os::unix::fs::MetadataExt as _;
use std::path::Path;

use daemon_core::model_work::cause::Cause;
use daemon_core::model_work::voice::switch::{Agreed, AgreedFile};
use sha2::{Digest as _, Sha256};
use uuid::Uuid;

use crate::model::fetch::hex;
use crate::model::load::files::open;

/// The files as the system knows them at the time of a check: a later write or a replaced file changes it.
#[derive(Debug, PartialEq, Eq)]
pub struct Seen(Vec<SeenFile>);

#[derive(Debug, PartialEq, Eq)]
struct SeenFile {
    name: String,
    place: (u64, u64),
    length: u64,
    changed: (i64, i64),
}

fn names(folder: &Path) -> Result<Vec<String>, Cause> {
    let entries = std::fs::read_dir(folder).map_err(|_| Cause::CopyUnknown)?;
    let mut names = Vec::new();
    for entry in entries {
        let name = entry.map_err(|_| Cause::FileRejected)?.file_name();
        names.push(name.into_string().map_err(|_| Cause::FileRejected)?);
    }
    names.sort_unstable();
    Ok(names)
}

pub fn seen(models: &Path, copy: Uuid) -> Result<Seen, Cause> {
    let folder = models.join("copies").join(copy.to_string());
    let mut seen = Vec::new();
    for name in names(&folder)? {
        let (file, length) = open(&folder.join(&name))?;
        let meta = file.metadata().map_err(|_| Cause::FileRejected)?;
        seen.push(SeenFile {
            name,
            place: (meta.dev(), meta.ino()),
            length,
            changed: (meta.ctime(), meta.ctime_nsec()),
        });
    }
    Ok(Seen(seen))
}

fn hash(path: &Path) -> Result<(u64, String), Cause> {
    let (mut file, _) = open(path)?;
    let (mut sum, mut length) = (Sha256::new(), 0u64);
    let mut buffer = vec![0u8; 1 << 20];
    loop {
        let read = file.read(&mut buffer).map_err(|_| Cause::FileRejected)?;
        if read == 0 {
            break;
        }
        sum.update(&buffer[..read]);
        length = length.saturating_add(u64::try_from(read).unwrap_or(u64::MAX));
    }
    let text = hex(&sum.finalize());
    Ok((length, text))
}

/// Reads each file of the copy, for a person who turns voice models on.
///
/// # Errors
/// `copy_unknown` when the copy is not on this machine; `file_rejected` for a link or a file that does not read.
pub fn read(models: &Path, copy: Uuid) -> Result<Agreed, Cause> {
    let folder = models.join("copies").join(copy.to_string());
    let mut files = Vec::new();
    for name in names(&folder)? {
        let (size_bytes, sha256) = hash(&folder.join(&name))?;
        files.push(AgreedFile {
            name,
            size_bytes,
            sha256,
        });
    }
    if files.is_empty() {
        return Err(Cause::CopyNotReady);
    }
    Ok(Agreed { copy, files })
}

/// Compares the copy with `agreed`, off the async threads: a model has gigabytes.
///
/// # Errors
/// `copy_changed` for a difference; the causes of [`read`].
pub async fn check(models: &Path, agreed: &Agreed) -> Result<Seen, Cause> {
    let (models, agreed) = (models.to_owned(), agreed.clone());
    tokio::task::spawn_blocking(move || {
        let before = seen(&models, agreed.copy)?;
        let same = read(&models, agreed.copy)? == agreed && seen(&models, agreed.copy)? == before;
        if same {
            Ok(before)
        } else {
            Err(Cause::CopyChanged)
        }
    })
    .await
    .map_err(|_| Cause::FileRejected)?
}
