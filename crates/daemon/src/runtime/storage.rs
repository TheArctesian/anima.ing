//! MET-037. The device discovers folders. Only local paths reach `open()`.
pub(super) mod browse;
use crate::{config::private_file, push::Event};
use chrono::Utc;
use daemon_core::wire::{FolderMeasurement, FolderPolicy, StorageReport};
#[cfg(unix)]
use rustix::fs::{self, AtFlags, FileType, Mode, OFlags};
use std::{
    path::{Path, PathBuf},
    time::{Duration, Instant},
};
use tokio::sync::mpsc::Sender;

#[cfg(unix)]
use std::os::fd::OwnedFd;
#[cfg(windows)]
mod windows;
#[cfg(windows)]
use windows::open;
#[cfg(unix)]
const OPEN: OFlags = OFlags::RDONLY
    .union(OFlags::DIRECTORY)
    .union(OFlags::NOFOLLOW)
    .union(OFlags::CLOEXEC);
const LIMIT: usize = 100_000;

pub(super) async fn run(
    config: PathBuf,
    mut policies: tokio::sync::watch::Receiver<Option<FolderPolicy>>,
    sender: Sender<Event>,
) {
    loop {
        let Some(policy) = policies.borrow_and_update().clone() else {
            if policies.changed().await.is_err() {
                return;
            }
            continue;
        };
        let started = tokio::time::Instant::now();
        let path = config.clone();
        let cancel = policies.clone();
        let mut task =
            tokio::task::spawn_blocking(move || sample_until(&path, &policy, Some(&cancel)));
        if let Ok(Ok(Some(report))) = tokio::time::timeout(Duration::from_mins(13), &mut task).await
        {
            if !policies.has_changed().unwrap_or(true)
                && sender.send(Event::Storage(report)).await.is_err()
            {
                return;
            }
        } else if !task.is_finished() {
            let _ = task.await;
        }
        tokio::select! {
            result = policies.changed() => if result.is_err() { return; },
            () = tokio::time::sleep_until(started+Duration::from_mins(15)) => {}
        }
    }
}

#[cfg(target_os = "macos")]
const ROOTS: &[&str] = &[
    "/private/var/log",
    "/private/var/db",
    "/Library/Caches",
    "/Library/Application Support",
    "/Applications",
    "/opt",
    "/usr/local",
    "/Users",
];
#[cfg(all(unix, not(target_os = "macos")))]
const ROOTS: &[&str] = &[
    "/var/log",
    "/var/cache",
    "/srv",
    "/opt",
    "/usr/local",
    "/data",
    "/var/www",
    "/var/lib",
    "/home",
    "/root",
];

#[cfg(unix)]
fn discover(roots: &[&str]) -> Vec<String> {
    roots
        .iter()
        .filter(|path| open(Path::new(path)).is_some())
        .map(|path| (*path).to_owned())
        .collect()
}

#[cfg(all(test, unix))]
fn sample(config: &Path, policy: &FolderPolicy) -> Option<StorageReport> {
    sample_until(config, policy, None)
}
type Cancellation = tokio::sync::watch::Receiver<Option<FolderPolicy>>;
fn sample_until(
    config: &Path,
    policy: &FolderPolicy,
    cancel: Option<&Cancellation>,
) -> Option<StorageReport> {
    let paths: Vec<String> = match private_file::read_within(config, 16384).ok()? {
        #[cfg(unix)]
        None => discover(ROOTS),
        #[cfg(windows)]
        None => windows::discover(),
        Some(data) => serde_json::from_slice(&data).ok()?,
    };
    let paths = browse::include_selected(config.parent()?, policy, paths);
    let mut report = StorageReport {
        sampled_at: Utc::now(),
        docker_mount: docker_mount(),
        folders: paths
            .into_iter()
            .map(|path| FolderMeasurement {
                path,
                mount: None,
                bytes: None,
            })
            .collect(),
    };
    if !report.valid(Utc::now()) {
        return None;
    }
    let deadline = Instant::now() + Duration::from_mins(12);
    let mut remaining = u32::try_from(
        report
            .folders
            .iter()
            .filter(|f| policy.enabled(&f.path))
            .count(),
    )
    .ok()?;
    for folder in &mut report.folders {
        if !policy.enabled(&folder.path) {
            continue;
        }
        let now = Instant::now();
        let mut scan = Scan {
            left: LIMIT,
            end: now + deadline.saturating_duration_since(now) / remaining,
            cancel: cancel.cloned(),
        };
        remaining -= 1;
        if let Some((dir, mount)) = open(Path::new(&folder.path)) {
            folder.mount = Some(mount);
            folder.bytes = scan.size(&dir, 0);
        }
    }
    Some(report)
}

// Linux bind mounts can share a device number. Match the actual mount ID too.
#[cfg(target_os = "linux")]
fn mount_id(dir: &OwnedFd) -> Option<u64> {
    use std::os::fd::AsRawFd as _;
    let info = std::fs::read_to_string(format!("/proc/self/fdinfo/{}", dir.as_raw_fd())).ok()?;
    info.lines()
        .find_map(|line| line.strip_prefix("mnt_id:"))?
        .trim()
        .parse()
        .ok()
}

#[cfg(all(unix, not(target_os = "linux")))]
fn mount_id(dir: &OwnedFd) -> Option<u64> {
    u64::try_from(fs::fstat(dir).ok()?.st_dev).ok()
}

#[cfg(unix)]
fn open(path: &Path) -> Option<(OwnedFd, String)> {
    if !path.is_absolute() {
        return None;
    }
    let mut dir = fs::open("/", OPEN, Mode::empty()).ok()?;
    let mut device = mount_id(&dir)?;
    let mut mount = PathBuf::from("/");
    let mut here = mount.clone();
    for part in path.iter().skip(1) {
        if part == ".." {
            return None;
        }
        dir = fs::openat(&dir, part, OPEN, Mode::empty()).ok()?;
        here.push(part);
        let next = mount_id(&dir)?;
        if next != device {
            mount.clone_from(&here);
            device = next;
        }
    }
    #[cfg(target_os = "macos")]
    if fs::open("/System/Volumes/Data", OPEN, Mode::empty())
        .ok()
        .as_ref()
        .and_then(mount_id)
        == Some(device)
    {
        mount = PathBuf::from("/System/Volumes/Data");
    }
    Some((dir, mount.to_str()?.to_owned()))
}

struct Scan {
    left: usize,
    end: Instant,
    cancel: Option<Cancellation>,
}
impl Scan {
    fn step(&mut self) -> Option<()> {
        if self.left == 0 {
            std::thread::sleep(Duration::from_millis(10));
            self.left = LIMIT;
        }
        self.left -= 1;
        (Instant::now() < self.end
            && !self
                .cancel
                .as_ref()
                .is_some_and(|rx| rx.has_changed().unwrap_or(true)))
        .then_some(())
    }
    #[cfg(unix)]
    fn size(&mut self, dir: &OwnedFd, depth: usize) -> Option<u64> {
        if depth >= 64 || Instant::now() >= self.end {
            return None;
        }
        let base = fs::fstat(dir).ok()?;
        let mount = mount_id(dir)?;
        let mut total = 0u64;
        for entry in fs::Dir::read_from(dir).ok()? {
            let entry = entry.ok()?;
            let name = entry.file_name();
            if matches!(name.to_bytes(), b"." | b"..") {
                continue;
            }
            self.step()?;
            let stat = fs::statat(dir, name, AtFlags::SYMLINK_NOFOLLOW).ok()?;
            if stat.st_dev != base.st_dev {
                return None;
            }
            let bytes = match FileType::from_raw_mode(stat.st_mode) {
                FileType::Directory => {
                    let child = fs::openat(dir, name, OPEN, Mode::empty()).ok()?;
                    let held = fs::fstat(&child).ok()?;
                    if held.st_dev != base.st_dev
                        || held.st_ino != stat.st_ino
                        || mount_id(&child)? != mount
                    {
                        return None;
                    }
                    self.size(&child, depth + 1)?
                }
                FileType::RegularFile => {
                    if stat.st_nlink != 1 {
                        return None;
                    }
                    u64::try_from(stat.st_blocks).ok()?.checked_mul(512)?
                }
                _ => continue,
            };
            total = total.checked_add(bytes)?;
        }
        Some(total)
    }
}

#[cfg(any(target_os = "macos", windows))]
mod desktop;
#[cfg(any(target_os = "macos", windows))]
use desktop::docker_mount;
#[cfg(not(any(target_os = "macos", windows, target_os = "linux")))]
fn docker_mount() -> Option<String> {
    None
}

/// Confirm the system daemon and its active data root, without Docker socket access.
#[cfg(target_os = "linux")]
fn docker_mount() -> Option<String> {
    let pid = std::fs::read_to_string("/run/docker.pid")
        .ok()?
        .trim()
        .parse::<u32>()
        .ok()?;
    let proc = PathBuf::from(format!("/proc/{pid}"));
    if std::fs::read_link(proc.join("exe")).ok()?.file_name()? != "dockerd"
        || std::fs::read_link(proc.join("ns/mnt")).ok()?
            != std::fs::read_link("/proc/self/ns/mnt").ok()?
    {
        return None;
    }
    // A configuration file may have changed since startup. Use the volume
    // metadata database held open by this daemon, even for a custom data root.
    let mut found = None;
    for (index, entry) in std::fs::read_dir(proc.join("fd")).ok()?.enumerate() {
        if index >= 4096 {
            return None;
        }
        let Ok(target) = std::fs::read_link(entry.ok()?.path()) else {
            continue;
        };
        if target.ends_with("volumes/metadata.db") {
            let root = target.parent()?.parent()?;
            let (_, mount) = open(root)?;
            if found.is_some() {
                return None;
            }
            found = Some(mount);
        }
    }
    found
}

#[cfg(all(test, unix))]
mod tests;
