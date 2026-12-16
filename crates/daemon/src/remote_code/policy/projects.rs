//! Every component below the private root must be a project created by this daemon.
use super::{LaunchParameters, Policy, Refusal, Target, private_file, real};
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
    if folder == root || !folder.starts_with(root) {
        return false;
    }
    let Some(parent) = folder.parent() else {
        return false;
    };
    if parent != root && (parent.parent() != Some(root) || !registered(dir, root, parent)) {
        return false;
    }
    identity(parent, folder).is_some_and(|(key, value)| {
        private_file::read(&dir.join(key))
            .ok()
            .flatten()
            .is_some_and(|bytes| bytes.as_slice() == value.as_bytes())
    })
}

fn create(dir: &Path, root: &Path, folder: &Path) -> Option<()> {
    let base = folder.parent()?;
    let nested = base != root;
    if nested && (base.parent()? != root || !registered(dir, root, base)) {
        return None;
    }
    let name = folder.file_name()?.to_str()?;
    if base.join(name).as_os_str() != folder.as_os_str()
        || !name.starts_with(char::is_alphanumeric)
        || name.chars().count() > 80
        || !name
            .chars()
            .all(|c| c.is_alphanumeric() || " ._-".contains(c))
    {
        return None;
    }
    let flags = OFlags::RDONLY | OFlags::DIRECTORY | OFlags::NOFOLLOW | OFlags::CLOEXEC;
    let top = open(root, flags, Mode::empty()).ok()?;
    let parent = if nested {
        let fd = openat(&top, base.file_name()?, flags, Mode::empty()).ok()?;
        let stat = fstat(&fd).ok()?;
        let (_, expected) = identity(root, base)?;
        if format!("{}:{}", stat.st_dev, stat.st_ino) != expected || !registered(dir, root, base) {
            return None;
        }
        fd
    } else {
        top
    };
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
    for index in 0..rows.len() {
        if rows.len() >= 24 {
            break;
        }
        let nested = children(&rows[index], 32);
        rows.extend(nested.into_iter().take(24 - rows.len()));
    }
    rows
}

impl Policy {
    pub(crate) fn prepare_launch(
        &self,
        project: Uuid,
        launch: &LaunchParameters,
        targets: &[Target],
    ) -> Result<agent_threads::drive::Mode, Refusal> {
        if let Some(root) = self.workspace.as_deref()
            && let Some(base) = launch.folder.parent()
            && (base == root || (base.parent() == Some(root) && registered(&self.dir, root, base)))
            && !registered(&self.dir, root, &launch.folder)
        {
            if launch.unattended
                || launch.session.is_some()
                || launch.access != agent_threads::drive::Mode::Ask
            {
                return Err(Refusal::TargetUnavailable);
            }
            let mut parent = launch.clone();
            base.clone_into(&mut parent.folder);
            self.check_launch(project, &parent, targets)?;
            create(&self.dir, root, &launch.folder).ok_or(Refusal::FolderNotPermitted)?;
        }
        self.check_launch(project, launch, targets)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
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
        assert!(create(&dir, &root, &nested.join("too deep")).is_none());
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
}
