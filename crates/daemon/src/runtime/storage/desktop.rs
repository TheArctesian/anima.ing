//! Docker Desktop stores its Linux filesystem in a host disk image.
//! Report only an unambiguous local backing volume. Never add the VM size to folder totals.
use super::open;
use std::path::Path;

#[cfg(target_os = "macos")]
const IMAGES: &[&str] = &[
    "Library/Containers/com.docker.docker/Data/vms/0/data/Docker.raw",
    "Library/Containers/com.docker.docker/Data/vms/0/data/Docker.qcow2",
];
#[cfg(windows)]
const IMAGES: &[&str] = &[
    "AppData/Local/Docker/wsl/disk/docker_data.vhdx",
    "AppData/Local/Docker/wsl/data/ext4.vhdx",
];

fn backing(profile: &str, image: &str) -> Option<String> {
    let (dir, mount) = format!("{profile}/{image}")
        .rsplit_once('/')
        .and_then(|(parent, _)| open(Path::new(parent)))?;
    let name = Path::new(image).file_name()?;
    #[cfg(unix)]
    {
        use super::{AtFlags, FileType, fs};
        let stat = fs::statat(&dir, name, AtFlags::SYMLINK_NOFOLLOW).ok()?;
        (stat.st_size > 0 && FileType::from_raw_mode(stat.st_mode) == FileType::RegularFile)
            .then_some(mount)
    }
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt as _;
        let meta = std::fs::symlink_metadata(dir.join(name)).ok()?;
        (meta.is_file() && meta.len() > 0 && meta.file_attributes() & 0x400 == 0).then_some(mount)
    }
}

pub(super) fn docker_mount() -> Option<String> {
    #[cfg(target_os = "macos")]
    let roots = vec!["/Users".to_owned()];
    #[cfg(windows)]
    let roots = super::windows::directories("/")?
        .into_iter()
        .map(|drive| format!("{drive}/Users"))
        .collect::<Vec<_>>();
    let mut found = None;
    for root in roots {
        let Some(profiles) = super::browse::directories(&root) else {
            continue;
        };
        for profile in profiles {
            for image in IMAGES {
                if let Some(mount) = backing(&profile, image) {
                    if found.as_ref().is_some_and(|known| known != &mount) {
                        return None;
                    }
                    found = Some(mount);
                }
            }
        }
    }
    found
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    #[test]
    fn workspace_backing_requires_a_real_image() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path().canonicalize().unwrap();
        let profile = root.to_str().unwrap();
        std::fs::write(root.join("disk"), b"disk").unwrap();
        assert!(backing(profile, "disk").is_some());
        std::os::unix::fs::symlink(root.join("disk"), root.join("alias")).unwrap();
        assert!(backing(profile, "alias").is_none());
    }
}
