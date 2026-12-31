//! Every component below the private root must be a project created by this daemon.
use super::{LaunchParameters, Policy, Refusal, Target, private_file, real};
use agent_threads::project::phone::{DEPTH, component};
use base64::{Engine as _, engine::general_purpose::URL_SAFE_NO_PAD};
use rustix::fs::{Mode, OFlags, fstat, mkdirat, open, openat};
use sha2::{Digest, Sha256};
use std::{os::unix::fs::MetadataExt, path::Path};
use uuid::Uuid;

fn identity(root: &Path, folder: &Path) -> Option<(String, String)> {
    if folder.parent()? != root
        || real(folder)? != folder
        || !private_file::folder_private(folder).ok()?
    {
        return None;
    }
    let meta = folder.symlink_metadata().ok()?;
    let hash = Sha256::digest(folder.as_os_str().as_encoded_bytes());
    Some((
        format!("phone-{}", URL_SAFE_NO_PAD.encode(hash)),
        format!("{}:{}", meta.dev(), meta.ino()),
    ))
}

pub(crate) fn registered(dir: &Path, root: &Path, folder: &Path) -> bool {
    let Ok(relative) = folder.strip_prefix(root) else {
        return false;
    };
    if !(1..=DEPTH).contains(&relative.components().count()) {
        return false;
    }
    let mut base = root.to_owned();
    for part in relative {
        let child = base.join(part);
        if !verified(dir, &base, &child, None) {
            return false;
        }
        base = child;
    }
    base.as_os_str() == folder.as_os_str()
}

fn verified(dir: &Path, base: &Path, child: &Path, opened: Option<&str>) -> bool {
    identity(base, child).is_some_and(|(key, value)| {
        opened.is_none_or(|id| id == value)
            && private_file::read(&dir.join(key))
                .ok()
                .flatten()
                .is_some_and(|bytes| same_folder(&bytes, &value))
    })
}

/// macOS gives a volume its device number at each mount, so a restart can change the number of the
/// same folder. A stored `device:inode` record therefore holds by its inode alone; the device stays
/// in it because an older daemon compares the whole text.
fn same_folder(stored: &[u8], current: &str) -> bool {
    let inode = |text: &str| {
        let (device, inode) = text.split_once(':')?;
        device.parse::<u64>().ok()?;
        inode.parse::<u64>().ok()
    };
    std::str::from_utf8(stored)
        .ok()
        .and_then(inode)
        .is_some_and(|stored| inode(current) == Some(stored))
}

#[cfg(test)]
fn create(dir: &Path, root: &Path, folder: &Path) -> Option<()> {
    make(dir, root, folder, None)
}

fn make(dir: &Path, root: &Path, folder: &Path, browse: Option<&Policy>) -> Option<()> {
    let base = folder.parent()?;
    let relative = base.strip_prefix(root).ok()?;
    let name = folder.file_name()?.to_str()?;
    if relative.components().count() >= DEPTH
        || !component(name)
        || base.join(name).as_os_str() != folder.as_os_str()
    {
        return None;
    }
    let flags = OFlags::RDONLY | OFlags::DIRECTORY | OFlags::NOFOLLOW | OFlags::CLOEXEC;
    let mut parent = open(root, flags, Mode::empty()).ok()?;
    let mut previous = root.to_owned();
    for part in relative {
        if !component(part.to_str()?) {
            return None;
        }
        let next = previous.join(part);
        let fd = openat(&parent, part, flags, Mode::empty()).ok()?;
        let stat = fstat(&fd).ok()?;
        let opened = format!("{}:{}", stat.st_dev, stat.st_ino);
        if !verified(dir, &previous, &next, Some(&opened))
            && !browse.is_some_and(|policy| {
                policy.visible_child(root, &next)
                    && identity(&previous, &next).is_some_and(|(_, value)| value == opened)
            })
        {
            return None;
        }
        parent = fd;
        previous = next;
    }
    if previous.as_os_str() != base.as_os_str() {
        return None;
    }
    mkdirat(&parent, name, Mode::RWXU).ok()?;
    let made = openat(&parent, name, flags, Mode::empty()).ok()?;
    let stat = fstat(&made).ok()?;
    let (key, value) = identity(base, folder)?;
    if value != format!("{}:{}", stat.st_dev, stat.st_ino) {
        return None;
    }
    private_file::write(dir, &key, value.as_bytes()).ok()?;
    Some(())
}

/// Prefer top-level projects and bound the work of each inventory refresh.
pub(super) fn locations(dir: &Path, root: &Path) -> Vec<std::path::PathBuf> {
    let children = |base: &Path, cap| {
        let mut rows: Vec<_> = base
            .read_dir()
            .into_iter()
            .flatten()
            .take(cap)
            .flatten()
            .map(|entry| entry.path())
            .filter(|path| registered(dir, root, path))
            .collect();
        rows.sort();
        rows
    };
    let mut rows = children(root, 256);
    rows.truncate(24);
    let mut index = 0;
    while index < rows.len() && rows.len() < 24 {
        let nested = children(&rows[index], 32);
        rows.extend(nested.into_iter().take(24 - rows.len()));
        index += 1;
    }
    rows
}

impl Policy {
    /// A scoped enrollment never falls back to the general folder list. For
    /// manual sharing the exact private directory must itself be both a local
    /// start grant and a published project, never just a permitted ancestor.
    pub(super) fn creation_root(&self, target: &Target) -> bool {
        if let Some(root) = &self.workspace {
            return target.folder == *root;
        }
        let path = &target.folder;
        path != &self.user
            && path.parent().is_some()
            && self.settings.targets.contains(target)
            && self.roots.contains(path)
            && private_file::folder_private(path).unwrap_or(false)
            && self.publishable(path)
    }

    fn creation_parent<'a>(
        &self,
        project: Uuid,
        launch: &LaunchParameters,
        targets: &'a [Target],
    ) -> Option<&'a Path> {
        let base = launch.folder.parent()?;
        targets
            .iter()
            .find(|t| {
                t.program == launch.program
                    && t.project == project
                    && self.creation_root(t)
                    && (base == t.folder
                        || registered(&self.dir, &t.folder, base)
                        || self.existing(t, base))
            })
            .map(|t| t.folder.as_path())
    }

    pub(crate) fn prepare_launch(
        &self,
        project: Uuid,
        launch: &LaunchParameters,
        targets: &[Target],
    ) -> Result<agent_threads::drive::Mode, Refusal> {
        if let Some(root) = self.creation_parent(project, launch, targets)
            && let Some(base) = launch.folder.parent()
            && !registered(&self.dir, root, &launch.folder)
        {
            if launch.unattended
                || launch.session.is_some()
                || launch.access != agent_threads::drive::Mode::Ask
            {
                return Err(Refusal::TargetUnavailable);
            }
            if self.visible_child(root, &launch.folder)
                && targets.iter().any(|t| {
                    t.project == project && t.program == launch.program && t.folder == launch.folder
                })
            {
                return self.check_launch(project, launch, targets);
            }
            let mut parent = launch.clone();
            base.clone_into(&mut parent.folder);
            self.check_launch(project, &parent, targets)?;
            make(&self.dir, root, &launch.folder, Some(self)).ok_or(Refusal::FolderNotPermitted)?;
        }
        self.check_launch(project, launch, targets)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn numbered_workspace_checks_every_parent_and_bounds_depth() {
        let tmp = tempfile::tempdir().unwrap();
        let dir = tmp.path().canonicalize().unwrap();
        let root = dir.join("Anima-Workspaces-501");
        std::fs::create_dir(&root).unwrap();
        let child = root.join("one");
        let nested = child.join("two");
        create(&dir, &root, &child).unwrap();
        create(&dir, &root, &nested).unwrap();
        let mut last = nested.clone();
        for _ in 2..DEPTH {
            last = last.join("sub");
            assert!(create(&dir, &root, &last).is_some());
        }
        assert!(locations(&dir, &root).contains(&last));
        assert!(create(&dir, &root, &last.join("too deep")).is_none());
        std::fs::rename(&child, root.join("old")).unwrap();
        std::os::unix::fs::symlink(root.join("old"), &child).unwrap();
        assert!(!registered(&dir, &root, &last));
        assert!(create(&dir, &root, &nested.join("new")).is_none());
    }

    #[test]
    fn creates_one_private_child_and_never_adopts_existing_paths() {
        let tmp = tempfile::tempdir().unwrap();
        let dir = tmp.path().canonicalize().unwrap();
        let root = dir.join("Anima-Workspaces");
        std::fs::create_dir(&root).unwrap();
        let child = root.join("My project");
        assert!(create(&dir, &root, &child).is_some());
        assert!(registered(&dir, &root, &child));
        assert!(create(&dir, &root, &child).is_none());
        for name in ["../escape", "one/two", ".hidden", "bad\\name"] {
            assert!(create(&dir, &root, &root.join(name)).is_none());
        }
        let nested = child.join("Clock");
        assert!(create(&dir, &root, &nested).is_some());
        assert!(registered(&dir, &root, &nested));
        assert_eq!(locations(&dir, &root), vec![child.clone(), nested.clone()]);
        let unrelated = root.join("Other");
        std::fs::create_dir(&unrelated).unwrap();
        assert!(create(&dir, &root, &unrelated.join("Clock")).is_none());
        std::fs::rename(&child, root.join("old")).unwrap();
        std::os::unix::fs::symlink(root.join("old"), &child).unwrap();
        assert!(!registered(&dir, &root, &child));
        assert!(!registered(&dir, &root, &nested));

        assert!(create(&dir, &root, &child.join("New")).is_none());
        assert!(create(&dir, &root, &child).is_none());
    }

    #[test]
    fn a_project_survives_a_restart_that_renumbers_its_volume_but_not_a_new_inode() {
        let tmp = tempfile::tempdir().unwrap();
        let dir = tmp.path().canonicalize().unwrap();
        let root = dir.join("Anima-Workspaces");
        std::fs::create_dir(&root).unwrap();
        let child = root.join("one");
        let nested = child.join("two");
        create(&dir, &root, &child).unwrap();
        create(&dir, &root, &nested).unwrap();
        let store = |folder: &Path, device: u64, inode: u64| {
            let (key, _) = identity(folder.parent().unwrap(), folder).unwrap();
            private_file::write(&dir, &key, format!("{device}:{inode}").as_bytes()).unwrap();
        };
        let meta = |folder: &Path| folder.symlink_metadata().unwrap();
        for folder in [&child, &nested] {
            store(folder, meta(folder).dev() + 1, meta(folder).ino());
        }
        assert!(registered(&dir, &root, &nested));
        assert_eq!(locations(&dir, &root), vec![child.clone(), nested.clone()]);
        assert!(create(&dir, &root, &nested.join("three")).is_some());

        store(&child, meta(&child).dev(), meta(&child).ino() + 1);
        assert!(!registered(&dir, &root, &child));
        assert!(!registered(&dir, &root, &nested));
        assert_eq!(locations(&dir, &root), Vec::<std::path::PathBuf>::new());
        assert!(create(&dir, &root, &child.join("four")).is_none());
    }
}
