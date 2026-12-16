//! `runtime_install` (Section 6, CAG-008): no shell, no install script, no package manager.

mod bundle;
mod hardware;
pub(in crate::model) use hardware::check;
#[cfg(all(target_os = "linux", target_arch = "x86_64"))]
pub(in crate::model) mod vulkan;

use std::path::{Path, PathBuf};

use tempfile::TempDir;

use daemon_core::model_work::cause::Cause;
use daemon_core::model_work::folders::Folders;
use daemon_core::model_work::names::Word as _;
use daemon_core::model_work::releases::catalog::Bundle;
use daemon_core::model_work::releases::fetch::{FetchOrder, child_deadline};
use daemon_core::model_work::releases::{self, Release, SourceEntry, Sources};

use super::{fetch, folders, unpack};

pub const DEFAULT_RESERVE: u64 = 10 << 30;

/// The start of the name of the folder of an install that is not complete.
const UNPACKING: &str = ".unpack-";

pub struct Place<'a> {
    pub folders: &'a Folders,
    pub sources: &'a Sources,
    pub os: &'a str,
    pub architecture: &'a str,
    pub reserve: u64,
    /// The daemon program, which runs the child fetch process.
    pub program: &'a Path,
}

#[derive(Clone)]
pub struct Target {
    pub folders: Folders,
    pub release: Release,
    pub entry: SourceEntry,
    pub reserve: u64,
}

#[must_use]
pub fn installed(folders: &Folders, release: &Release, entry: &SourceEntry) -> bool {
    let program = folders.release(release).join(&entry.program);
    std::fs::symlink_metadata(program).is_ok_and(|meta| meta.is_file())
}

fn fits(path: &Path, need: u64, reserve: u64) -> bool {
    folders::free_bytes(path).is_ok_and(|free| free >= need.saturating_add(reserve))
}

pub(super) async fn verify(program: &Path, bundle: Option<Bundle>) -> Result<(), Cause> {
    let Some(bundle) = bundle else {
        return Ok(());
    };
    let path = program.to_owned();
    tokio::task::spawn_blocking(move || bundle::check(&path, bundle))
        .await
        .map_err(|_| Cause::Checksum)?
}

// Jobs and the worker can arrive together. Only one installation may write
// into the runtime folder. Waiters see the final rename and share the download.
static INSTALL: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

/// # Errors
/// The cause of Section 5 for the first step that fails.
pub async fn install(release: &Release, place: &Place<'_>) -> Result<(), Cause> {
    let _guard = INSTALL.lock().await;
    releases::accepted(release)?;
    let entry = place.sources.find(release, place.os, place.architecture)?;
    check(release.backend, entry.bundle).await?;
    if installed(place.folders, release, entry) {
        let program = place.folders.release(release).join(&entry.program);
        return verify(&program, entry.bundle).await;
    }
    folders::make_all(place.folders).map_err(|_| Cause::LimitDisk)?;
    let roots = [&place.folders.state, &place.folders.runtimes];
    let need = entry.bundle.map_or(entry.size_bytes, |bundle| {
        let extra = bundle.dependency.map_or(0, |dep| dep.bytes);
        bundle.bytes.saturating_add(entry.size_bytes.max(extra))
    });
    if !roots.iter().all(|root| fits(root, need, place.reserve)) {
        return Err(Cause::LimitDisk);
    }
    let target = Target {
        folders: place.folders.clone(),
        release: release.clone(),
        entry: entry.clone(),
        reserve: place.reserve,
    };
    let temporary = unpack_folder(&target)?;
    let order = order(&target, temporary.path())?;
    fetch::spawn::fetch_in_child(place.program, &order, child_deadline(entry.size_bytes)).await?;
    if let Some(bundle) = entry.bundle {
        dependency(&target, place.program, temporary.path(), bundle).await?;
    }
    tokio::task::spawn_blocking(move || settle(temporary, &target))
        .await
        .map_err(|_| Cause::LimitDisk)?
}

// Upstream ships CUDA user-space libraries separately. The verified ggml
// backend uses $ORIGIN. Never mutate the system library path or install a driver.
async fn dependency(
    target: &Target,
    program: &Path,
    root: &Path,
    bundle: Bundle,
) -> Result<(), Cause> {
    let Some(dep) = bundle.dependency else {
        return Ok(());
    };
    let temp = unpack_folder(target)?;
    let mut request = order(target, temp.path())?;
    request.address = dep.address();
    request.sha256 = dep.digest.to_owned();
    request.size_bytes = dep.bytes;
    fetch::spawn::fetch_in_child(program, &request, child_deadline(dep.bytes)).await?;
    let into = root.join(bundle.directory);
    for file in dep.files {
        let source = temp.path().join(dep.directory).join(file);
        if !source.symlink_metadata().is_ok_and(|m| m.is_file()) {
            return Err(Cause::ArchiveRejected);
        }
        std::fs::rename(source, into.join(file)).map_err(|_| Cause::LimitDisk)?;
    }
    Ok(())
}

fn order(target: &Target, into: &Path) -> Result<FetchOrder, Cause> {
    let text = |path: &Path| path.to_str().map(str::to_owned).ok_or(Cause::LimitDisk);
    Ok(FetchOrder {
        runtime: target.release.runtime.as_str().to_owned(),
        address: target.entry.address.clone(),
        sha256: target.entry.sha256.clone(),
        size_bytes: target.entry.size_bytes,
        archive_folder: text(&target.folders.state)?,
        unpack_folder: text(into)?,
        reserve: target.reserve,
        parent: std::process::id(),
    })
}

/// Unpacks a verified `archive` and renames its folder into place. Blocking.
///
/// # Errors
/// As [`unpack::unpack`]; `archive_rejected` when the archive has no program at its entry's path.
pub fn place_archive(archive: std::fs::File, target: &Target) -> Result<(), Cause> {
    let temporary = unpack_folder(target)?;
    let parent: PathBuf = temporary.path().to_owned();
    let holds = || fits(&parent, 0, target.reserve);
    let format = target.entry.format().ok_or(Cause::RuntimeNotConfigured)?;
    unpack::unpack(archive, format, temporary.path(), holds)?;
    settle(temporary, target)
}

fn unpack_folder(target: &Target) -> Result<TempDir, Cause> {
    use std::os::unix::fs::PermissionsExt as _;
    let runtime = target.release.runtime.as_str();
    folders::private_below(&target.folders.runtimes, Path::new(runtime))
        .map_err(|_| Cause::LimitDisk)?;
    let temporary = tempfile::Builder::new()
        .prefix(UNPACKING)
        .tempdir_in(target.folders.runtimes.join(runtime))
        .map_err(|_| Cause::LimitDisk)?;
    // The folder becomes `<version>-<backend>/`; its mode must not follow the umask (Section 6).
    std::fs::set_permissions(temporary.path(), std::fs::Permissions::from_mode(0o755))
        .map_err(|_| Cause::LimitDisk)?;
    Ok(temporary)
}

/// Removes each folder of an install that an earlier run of the daemon left (SF-317); the daemon
/// calls it once at start, before any claim. A link is not followed and not removed.
///
/// # Errors
/// An I/O error of a folder of `runtimes`.
pub fn clear_unpacks(runtimes: &Path) -> std::io::Result<usize> {
    let mut cleared = 0;
    for runtime in children(runtimes)? {
        for entry in children(&runtime)? {
            let name = entry.file_name().unwrap_or_default().to_string_lossy();
            if name.starts_with(UNPACKING) && is_real_folder(&entry) {
                std::fs::remove_dir_all(&entry)?;
                cleared += 1;
            }
        }
    }
    Ok(cleared)
}

/// The real folders in `folder`: none when it is missing.
fn children(folder: &Path) -> std::io::Result<Vec<PathBuf>> {
    let entries = match std::fs::read_dir(folder) {
        Ok(entries) => entries,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(error),
    };
    let mut folders = Vec::new();
    for entry in entries {
        let path = entry?.path();
        if is_real_folder(&path) {
            folders.push(path);
        }
    }
    Ok(folders)
}

fn is_real_folder(path: &Path) -> bool {
    std::fs::symlink_metadata(path).is_ok_and(|meta| meta.is_dir())
}

fn settle(temporary: TempDir, target: &Target) -> Result<(), Cause> {
    let program = temporary.path().join(&target.entry.program);
    if !std::fs::symlink_metadata(&program).is_ok_and(|meta| meta.is_file()) {
        return Err(Cause::ArchiveRejected);
    }
    if let Some(bundle) = target.entry.bundle {
        bundle::check(&program, bundle)?;
    }
    std::fs::rename(temporary.path(), target.folders.release(&target.release))
        .map_err(|_| Cause::LimitDisk)?;
    let _ = temporary.keep();
    Ok(())
}
