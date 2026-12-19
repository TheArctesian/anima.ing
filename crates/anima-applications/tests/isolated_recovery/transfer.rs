//! The copy of one place into another, file by file, and the check of a copy against its
//! measure (`copies.json` of K10 Section 6.4.5).

use std::collections::BTreeMap;

use sha2::{Digest as _, Sha256};

use super::engine::{Engine, Files, Place, Stop};

/// What `copies.json` records for one folder: the count of entries, the bytes of the regular
/// files and, as H175 proposes, a digest of each path and its bytes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Measure {
    entries: usize,
    bytes: u64,
    digest: Vec<u8>,
}

impl Measure {
    pub(crate) fn of(files: &Files) -> Self {
        let mut digest = Sha256::new();
        for (path, bytes) in files {
            digest.update((path.len() as u64).to_be_bytes());
            digest.update(path.as_bytes());
            digest.update((bytes.len() as u64).to_be_bytes());
            digest.update(bytes);
        }
        Self {
            entries: files.len(),
            bytes: files.values().map(|bytes| bytes.len() as u64).sum(),
            digest: digest.finalize().to_vec(),
        }
    }

    pub(crate) const fn bytes(&self) -> u64 {
        self.bytes
    }
}

/// `copies.json`: for each mount key, the place that was copied and its measure.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Manifest {
    pub(crate) folders: BTreeMap<String, (Place, Measure)>,
}

/// How a copy is compared with its measure.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Check {
    /// K10 version 0.6: the count of the entries and the bytes of the regular files.
    CountAndBytes,
    /// Proposed by H175: also a digest of each path and its bytes.
    Digest,
}

impl Check {
    pub(crate) fn agrees(self, expected: &Measure, found: &Measure) -> bool {
        let counted = expected.entries == found.entries && expected.bytes == found.bytes;
        match self {
            Self::CountAndBytes => counted,
            Self::Digest => counted && expected.digest == found.digest,
        }
    }
}

/// `docker container cp` of each file of `from` into `to`, with the faults of the engine.
///
/// # Errors
/// `Timeout` at the deadline, `Failed` when the copy command ends early, `NoSpace` when the
/// destination file system is full. The files written before the stop stay in `to`.
pub(crate) fn copy(
    engine: &mut Engine,
    (from, to): (&Place, &Place),
    deadline: u64,
) -> Result<(), Stop> {
    for (path, mut bytes) in engine.tree(from) {
        if engine.ticks >= deadline {
            return Err(Stop::Timeout);
        }
        if engine.faults.fail_after == Some(engine.written) {
            return Err(Stop::Failed);
        }
        if engine.faults.lost_file == Some(path.as_str()) {
            continue;
        }
        if engine.faults.changed_file == Some(path.as_str())
            && let Some(first) = bytes.first_mut()
        {
            *first ^= 1;
        }
        engine.write(to, &path, bytes)?;
        let taken = std::mem::take(&mut engine.faults.taken_mid_copy);
        let free = engine.free_of(to);
        *free = free.saturating_sub(taken);
    }
    Ok(())
}
