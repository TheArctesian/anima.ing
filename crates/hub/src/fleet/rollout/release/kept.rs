//! The folder in which the hub keeps the verified daemon releases (ROL-008): one folder
//! `<target>/<version>/` for each release, with the record, its signature and `anima-daemon`.
//!
//! A release comes in through a private folder of its own and gets its place with one rename, so
//! the folder of a release is whole or absent. The hub keeps the two highest versions of each
//! target, and each version that a machine runs or keeps as its previous version: a rollback
//! fetches the release of the version it goes back to (ROL-017, ROL-027). Each read checks the record and the file
//! again with the public key, and a folder that misses a file or that the check refuses is
//! removed: the folder is a copy of the release host, not a source of trust (ROL-007). A folder
//! that cannot be read stays.
//!
//! Two programs can use one folder (the hub and `anima-hub update fetch`, or a second hub). The
//! open, the keep, the prune and the check hold a lock on the file `.lock` of the folder, and each
//! incoming folder holds a lock on its own `.lock` while its fetch runs, so an open removes only
//! the incoming folder of a fetch that stopped (U11 review, F5).

use std::{
    fs::{self, TryLockError},
    io::{self, Read as _},
    path::{Path, PathBuf},
};

use release_record::{
    Database, Expected, FileCheck, MAX_RECORD_BYTES, Program, RECORD_FILE, SIGNATURE_FILE,
};
use updater_signature::PublicKey;

use super::{
    super::model::{Release, Target},
    fetch::{FetchError, Wanted},
};
use crate::fleet::builds::Version;

/// The most bytes of a signature file (K8 Section 8.3).
pub const MAX_SIGNATURE_BYTES: usize = daemon_core::wire::MAX_SIGNATURE_BYTES;

/// The highest releases that the hub keeps for each target: the current one and the one before
/// (ROL-008).
const KEPT_FOR_EACH_TARGET: usize = 2;

/// The start of the name of a folder that a release comes in through.
const INCOMING: &str = ".incoming-";

/// The lock file of the folder, and of each incoming folder.
const LOCK: &str = ".lock";

/// One verified release in the folder.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Kept {
    pub release: Release,
    /// The release cannot obey ROL-034: an automatic rollout must never take it (ROL-036).
    pub restore_needed: bool,
    /// The bytes of the record as they were signed (ROL-004).
    pub record: Vec<u8>,
    /// The text of the signature file.
    pub signature: String,
    /// The program file `anima-daemon` and its size in the record.
    pub file: PathBuf,
    pub size: u64,
}

/// The folder of the kept releases.
#[derive(Clone, Debug)]
pub struct Shelf {
    root: PathBuf,
}

/// A private folder in which one release comes in; dropped, it is removed and its lock ends.
pub(in crate::fleet::rollout) struct Incoming {
    folder: tempfile::TempDir,
    _owner: fs::File,
}

/// Holds the lock of `folder` until the file is dropped; it waits for a different holder.
fn locked(folder: &Path) -> io::Result<fs::File> {
    let file = fs::OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(folder.join(LOCK))?;
    file.lock()?;
    Ok(file)
}

/// True when no fetch holds the incoming `folder`: it has no lock file, or nobody holds its lock.
fn abandoned(folder: &Path) -> io::Result<bool> {
    let file = match fs::File::open(folder.join(LOCK)) {
        Ok(file) => file,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(true),
        Err(error) => return Err(error),
    };
    match file.try_lock() {
        Ok(()) => Ok(true),
        Err(TryLockError::WouldBlock) => Ok(false),
        Err(TryLockError::Error(error)) => Err(error),
    }
}

/// The text of a target in K8 Section 8.1 and in the paths of the release host.
#[must_use]
pub const fn target_text(target: Target) -> &'static str {
    match target {
        Target::LinuxX8664 => "linux-x86_64",
        Target::DarwinUniversal => "darwin-universal",
    }
}

pub(super) const fn record_target(target: Target) -> release_record::Target {
    match target {
        Target::LinuxX8664 => release_record::Target::LinuxX8664,
        Target::DarwinUniversal => release_record::Target::DarwinUniversal,
    }
}

/// Writes a new file that only the hub's user can read.
pub(super) fn write_private(path: &Path, bytes: &[u8]) -> io::Result<()> {
    let mut options = fs::OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
    io::Write::write_all(&mut options.open(path)?, bytes)
}

/// At most `limit` bytes of `path`, and one more when the file is longer, so that the check refuses it.
fn read_at_most(path: &Path, limit: usize) -> io::Result<Vec<u8>> {
    let mut bytes = Vec::new();
    fs::File::open(path)?
        .take(u64::try_from(limit).unwrap_or(u64::MAX).saturating_add(1))
        .read_to_end(&mut bytes)?;
    Ok(bytes)
}

/// `None` for a file of a release folder that is missing: the folder is broken, not busy, because
/// each change of the folder holds its lock (U11 final pass H4).
fn present<T>(opened: io::Result<T>) -> io::Result<Option<T>> {
    match opened {
        Ok(value) => Ok(Some(value)),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error),
    }
}

/// The record of one release folder and its signature, checked with `public` (ROL-007); the
/// program file is not read. `Ok(None)` when the record or the signature is missing or the check
/// refuses them.
///
/// # Errors
///
/// A file cannot be read.
fn record_of(
    folder: &Path,
    public: &PublicKey,
    target: Target,
    version: Version,
) -> io::Result<Option<(Kept, release_record::File)>> {
    let record = present(read_at_most(&folder.join(RECORD_FILE), MAX_RECORD_BYTES))?;
    let signature = present(read_at_most(
        &folder.join(SIGNATURE_FILE),
        MAX_SIGNATURE_BYTES,
    ))?;
    let (Some(record), Some(signature)) = (record, signature) else {
        return Ok(None);
    };
    let Some(signature) = String::from_utf8(signature)
        .ok()
        .filter(|text| text.len() <= MAX_SIGNATURE_BYTES)
    else {
        return Ok(None);
    };
    let expected = Expected {
        version,
        target: record_target(target),
        program: Program::Daemon,
    };
    let Ok(checked) = release_record::check(&record, &signature, public, expected) else {
        return Ok(None);
    };
    let kept = Kept {
        release: Release {
            version,
            target,
            replaces_from: checked.record.replaces_from,
        },
        restore_needed: checked.record.database == Database::RestoreNeeded,
        record,
        signature,
        file: folder.join(Program::Daemon.name()),
        size: checked.file.size,
    };
    Ok(Some((kept, checked.file)))
}

/// The check of ROL-010 on one release folder; `Ok(None)` when a file of it is missing, or the
/// check refuses the record, the signature, the size or the SHA-256 of the program file.
///
/// # Errors
///
/// A file cannot be read.
fn checked(
    folder: &Path,
    public: &PublicKey,
    target: Target,
    version: Version,
) -> io::Result<Option<Kept>> {
    let Some((kept, entry)) = record_of(folder, public, target, version)? else {
        return Ok(None);
    };
    let Some(mut reader) = present(fs::File::open(&kept.file))? else {
        return Ok(None);
    };
    let mut check = FileCheck::new(&entry);
    let mut chunk = vec![0; 64 * 1024];
    loop {
        let read = reader.read(&mut chunk)?;
        if read == 0 {
            break;
        }
        if check.update(&chunk[..read]).is_err() {
            return Ok(None);
        }
    }
    Ok(check.finish().is_ok().then_some(kept))
}

fn versions_of(folder: &Path) -> io::Result<Vec<(Version, PathBuf)>> {
    let mut versions = Vec::new();
    let entries = match fs::read_dir(folder) {
        Ok(entries) => entries,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(versions),
        Err(error) => return Err(error),
    };
    for entry in entries {
        let entry = entry?;
        let version = entry
            .file_name()
            .to_str()
            .and_then(|name| name.parse().ok());
        if let (Some(version), true) = (version, entry.file_type()?.is_dir()) {
            versions.push((version, entry.path()));
        }
    }
    versions.sort_by_key(|(version, _)| std::cmp::Reverse(*version));
    Ok(versions)
}

impl Shelf {
    /// The folder at `root`, with no read and no change: for the routes, which only read one
    /// release of it ([`Shelf::release`]).
    #[must_use]
    pub fn at(root: &Path) -> Self {
        Self {
            root: root.to_owned(),
        }
    }

    /// One kept release whose record and signature pass their check again (ROL-007); the program
    /// file is not hashed here, because each check of the folder ([`Shelf::held`]) did that and
    /// the machine checks it by itself (ROL-010). `None` when the hub keeps no such release, or
    /// cannot read it.
    #[must_use]
    pub fn release(&self, public: &PublicKey, target: Target, version: Version) -> Option<Kept> {
        let folder = self
            .root
            .join(target_text(target))
            .join(version.to_string());
        let found = record_of(&folder, public, target, version).ok().flatten();
        found.map(|(kept, _)| kept)
    }

    /// The highest kept release of `target` whose record and signature pass their check again, as
    /// [`Shelf::release`] reads it; `None` when the hub keeps none.
    #[must_use]
    pub fn newest(&self, public: &PublicKey, target: Target) -> Option<Kept> {
        let versions = versions_of(&self.root.join(target_text(target))).ok()?;
        versions
            .into_iter()
            .find_map(|(version, _)| self.release(public, target, version))
    }

    /// Opens the folder, made private when it is new, and removes what a stopped fetch left; the
    /// incoming folder of a fetch that runs stays.
    ///
    /// # Errors
    ///
    /// The folder cannot be made, read or locked.
    pub fn open(root: &Path) -> io::Result<Self> {
        let mut builder = fs::DirBuilder::new();
        builder.recursive(true);
        #[cfg(unix)]
        std::os::unix::fs::DirBuilderExt::mode(&mut builder, 0o700);
        builder.create(root)?;
        let _folder = locked(root)?;
        for entry in fs::read_dir(root)? {
            let entry = entry?;
            let incoming = entry
                .file_name()
                .to_str()
                .is_some_and(|name| name.starts_with(INCOMING));
            if incoming && abandoned(&entry.path())? {
                fs::remove_dir_all(entry.path())?;
            }
        }
        Ok(Self {
            root: root.to_owned(),
        })
    }

    /// A new private folder for one release that comes in, locked until it is dropped or kept.
    ///
    /// # Errors
    ///
    /// The folder cannot be made or locked.
    pub(in crate::fleet::rollout) fn incoming(&self) -> io::Result<Incoming> {
        let _folder = locked(&self.root)?;
        self.fresh_incoming()
    }

    /// [`Shelf::incoming`] for a caller that holds the lock of the folder already.
    fn fresh_incoming(&self) -> io::Result<Incoming> {
        let mut builder = tempfile::Builder::new();
        builder.prefix(INCOMING);
        #[cfg(unix)]
        builder.permissions(std::os::unix::fs::PermissionsExt::from_mode(0o700));
        let folder = builder.tempdir_in(&self.root)?;
        let owner = locked(folder.path())?;
        Ok(Incoming {
            folder,
            _owner: owner,
        })
    }

    /// Gives `incoming` its place as the folder of `release`. A folder of the same release that is
    /// there already is replaced, because only `incoming` was checked now. Returns the folder of
    /// the release.
    ///
    /// # Errors
    ///
    /// A rename failed.
    pub(super) fn keep(&self, incoming: Incoming, release: Release) -> Result<PathBuf, FetchError> {
        let _folder = locked(&self.root)?;
        let target = self.root.join(target_text(release.target));
        fs::create_dir_all(&target)?;
        let place = target.join(release.version.to_string());
        let replaced = self.fresh_incoming()?;
        if place.exists() {
            fs::rename(&place, replaced.path().join("before"))?;
        }
        fs::remove_file(incoming.path().join(LOCK))?;
        let Incoming { folder, _owner } = incoming;
        fs::rename(folder.keep(), &place)?;
        drop(replaced);
        Ok(place)
    }

    /// Removes each release of a target below its two highest that `needed` does not name: the
    /// version that a machine runs or keeps as its previous version stays (ROL-017).
    ///
    /// # Errors
    ///
    /// The folder cannot be read, or a removal failed.
    pub fn prune(&self, needed: &[Wanted]) -> io::Result<()> {
        let _folder = locked(&self.root)?;
        for target in [Target::LinuxX8664, Target::DarwinUniversal] {
            let versions = versions_of(&self.root.join(target_text(target)))?;
            for (version, stale) in versions.into_iter().skip(KEPT_FOR_EACH_TARGET) {
                if !needed.contains(&Wanted { version, target }) {
                    fs::remove_dir_all(stale)?;
                }
            }
        }
        Ok(())
    }

    /// Each kept release, highest version first for each target, after its check of ROL-010, with
    /// the lock of the folder. A folder that misses a file or that the check refuses is removed; a
    /// folder that cannot be read stays (U11 final pass H4). It reads each program file whole, so
    /// a caller on a task of the server runs it with `spawn_blocking`.
    ///
    /// # Errors
    ///
    /// The folder or a file of a release cannot be read, or a refused folder cannot be removed.
    pub fn held(&self, public: &PublicKey) -> io::Result<Vec<Kept>> {
        let _folder = locked(&self.root)?;
        let mut held = Vec::new();
        for target in [Target::LinuxX8664, Target::DarwinUniversal] {
            for (version, folder) in versions_of(&self.root.join(target_text(target)))? {
                match checked(&folder, public, target, version)? {
                    Some(kept) => held.push(kept),
                    None => fs::remove_dir_all(&folder)?,
                }
            }
        }
        Ok(held)
    }
}

impl Incoming {
    pub(in crate::fleet::rollout) fn path(&self) -> &Path {
        self.folder.path()
    }
}
