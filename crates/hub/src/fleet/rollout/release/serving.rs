//! What the two update routes give a daemon (K8 Section 8.3): the record and the program file of a
//! version only to a device to which the hub tells that version now, or whose previous version it is,
//! and only for the target of that device. A device whose newest batch had no `update` member gets
//! the release that the hub would tell it: the highest that it keeps for the asked target, never
//! lower than the version that the device runs (ROL-012, R-908 item 4). Each other request is
//! `404 NO_RELEASE`, so a daemon token is no way to read the store. At most two files go out at once; a third request is `503 UNAVAILABLE`.

use std::{io, sync::Arc};

use daemon_core::wire::{ReleaseRecord, UpdateRequest};
use tokio::sync::{OwnedSemaphorePermit, Semaphore};

use super::{
    super::{
        model::{Said, Target},
        said::target_named,
    },
    kept::Kept,
};
use crate::fleet::builds::Version;

/// The files that go out at the same time (K8 Section 8.3).
const FILES_AT_ONCE: usize = 2;

/// The release that a device asks for; `None` when its text names none.
fn asked(request: &UpdateRequest) -> Option<(Version, Target)> {
    Some((
        request.version.parse().ok()?,
        target_named(&request.target)?,
    ))
}

/// The kept release that `request` may get, from what the hub tells the device now (`told`), the
/// version that it runs (`installed`) and what it said in its newest accepted batch (`said`);
/// `None` is `404 NO_RELEASE`. `kept` holds the asked release and, for a device with no `update`
/// member, the highest that the hub keeps for the asked target.
#[must_use]
pub fn served<'k>(
    request: &UpdateRequest,
    (told, installed): (Option<Version>, Option<Version>),
    said: Option<&Said>,
    kept: &'k [Kept],
) -> Option<&'k Kept> {
    let (version, target) = asked(request)?;
    let for_device = match said {
        Some(said) => {
            said.target == Some(target) && (told == Some(version) || said.previous == Some(version))
        }
        None => {
            installed.is_some_and(|runs| version >= runs) && newest(kept, target) == Some(version)
        }
    };
    if !for_device {
        return None;
    }
    kept.iter()
        .find(|held| held.release.version == version && held.release.target == target)
}

/// The release that the hub would tell a device of `target` with no `update` member (R-908 item 4).
fn newest(kept: &[Kept], target: Target) -> Option<Version> {
    kept.iter()
        .filter(|held| held.release.target == target)
        .map(|held| held.release.version)
        .max()
}

/// The answer of `POST /daemon/v1/update/record`.
#[must_use]
pub fn record_answer(kept: &Kept) -> Option<ReleaseRecord> {
    ReleaseRecord::new(&kept.record, &kept.signature)
}

/// Opens the program file of `kept` for `POST /daemon/v1/update/file`, with its length.
///
/// # Errors
///
/// The file cannot be opened, or its length is not the size of the record, so that a changed file
/// never goes out under the record of a different one.
pub async fn program_file(kept: &Kept) -> io::Result<(tokio::fs::File, u64)> {
    let file = tokio::fs::File::open(&kept.file).await?;
    let length = file.metadata().await?.len();
    if length == kept.size {
        Ok((file, length))
    } else {
        Err(io::ErrorKind::InvalidData.into())
    }
}

/// The turns of the file route: a request that gets no turn is `503 UNAVAILABLE`.
#[derive(Clone, Debug)]
pub struct FileTurns {
    turns: Arc<Semaphore>,
}

impl Default for FileTurns {
    fn default() -> Self {
        Self {
            turns: Arc::new(Semaphore::new(FILES_AT_ONCE)),
        }
    }
}

impl FileTurns {
    /// A turn, held until the last byte went out; `None` when two files go out now.
    #[must_use]
    pub fn take(&self) -> Option<OwnedSemaphorePermit> {
        Arc::clone(&self.turns).try_acquire_owned().ok()
    }
}
