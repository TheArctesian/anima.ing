//! Slash-prefixed drive names are stable across the Windows device and Unix hub.
use super::{Scan, browse::allowed};
use daemon_core::wire::directory::MAX_ENTRIES;
use std::{
    fs,
    os::windows::fs::MetadataExt,
    path::{Path, PathBuf},
    time::{Duration, Instant},
};

fn ordinary(path: &Path) -> bool {
    fs::symlink_metadata(path).is_ok_and(|m| m.is_dir() && m.file_attributes() & 0x400 == 0)
}
fn drives() -> Vec<String> {
    let Ok(disks) = sysinfo::Disks::new_with_refreshed_list() else {
        return vec![];
    };
    disks
        .iter()
        .filter_map(|disk| {
            let letter = disk.mount_point().to_str()?.strip_suffix(":\\")?;
            (letter.len() == 1 && letter.as_bytes()[0].is_ascii_alphabetic())
                .then(|| format!("/{letter}:"))
        })
        .collect()
}
pub(super) fn open(path: &Path) -> Option<(PathBuf, String)> {
    let text = path.to_str()?;
    if !allowed(text) {
        return None;
    }
    let mut parts = text.strip_prefix('/')?.split('/');
    let drive = parts.next()?;
    if drive.len() != 2 || !drive.ends_with(':') || !drive.as_bytes()[0].is_ascii_alphabetic() {
        return None;
    }
    let mut here = PathBuf::from(format!("{drive}\\"));
    if !ordinary(&here) {
        return None;
    }
    for name in parts {
        if name.contains([':', '\\']) || name.ends_with(['.', ' ']) {
            return None;
        }
        here.push(name);
        if !ordinary(&here) {
            return None;
        }
    }
    Some((here, format!("/{drive}")))
}
pub(super) fn discover() -> Vec<String> {
    drives()
        .into_iter()
        .flat_map(|drive| {
            [
                "Users",
                "ProgramData",
                "Program Files",
                "Program Files (x86)",
                "Data",
                "Windows/Logs",
            ]
            .map(|folder| format!("{drive}/{folder}"))
        })
        .filter(|p| open(Path::new(p)).is_some())
        .take(10)
        .collect()
}
pub(super) fn directories(parent: &str) -> Option<Vec<String>> {
    if parent == "/" {
        return Some(drives());
    }
    let (dir, _) = open(Path::new(parent))?;
    let start = Instant::now();
    let mut found = vec![];
    for (i, item) in fs::read_dir(dir).ok()?.enumerate() {
        if i >= MAX_ENTRIES || start.elapsed() > Duration::from_secs(4) {
            return None;
        }
        let item = item.ok()?;
        let Ok(name) = item.file_name().into_string() else {
            continue;
        };
        let path = format!("{parent}/{name}");
        if allowed(&path) && ordinary(&item.path()) {
            found.push(path);
        }
    }
    Some(found)
}
impl Scan {
    pub(super) fn size(&mut self, dir: &Path, depth: usize) -> Option<u64> {
        if depth >= 64 || !ordinary(dir) {
            return None;
        }
        let mut total = 0u64;
        for entry in fs::read_dir(dir).ok()? {
            self.step()?;
            let path = entry.ok()?.path();
            let meta = fs::symlink_metadata(&path).ok()?;
            if meta.file_attributes() & 0x400 != 0 {
                continue;
            }
            let size = if meta.is_dir() {
                self.size(&path, depth + 1)?
            } else {
                anima_windows::files::allocated(&path).ok()?
            };
            total = total.checked_add(size)?;
        }
        Some(total)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn workspace_drive_rejects_unc_and_relative_components() {
        for path in [
            "//host/share",
            "/C:/..",
            "/C:/D:/tmp",
            "/C:/foo\\bar",
            "/C:/.. ",
        ] {
            assert!(open(Path::new(path)).is_none());
        }
    }
}
