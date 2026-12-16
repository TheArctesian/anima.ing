//! Only a direct child created by this daemon may inherit the personal workspace grant.
use super::{LaunchParameters, Policy, Refusal, Target, private_file, real};
use base64::{Engine as _, engine::general_purpose::URL_SAFE_NO_PAD};
use rustix::fs::{Mode, OFlags, mkdirat, open};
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
    identity(root, folder).is_some_and(|(key, value)| {
        private_file::read(&dir.join(key))
            .ok()
            .flatten()
            .is_some_and(|bytes| bytes.as_slice() == value.as_bytes())
    })
}

fn create(dir: &Path, root: &Path, folder: &Path) -> Option<()> {
    let name = folder.file_name()?.to_str()?;
    if root.join(name).as_os_str() != folder.as_os_str()
        || !name.starts_with(char::is_alphanumeric)
        || name.chars().count() > 80
        || !name
            .chars()
            .all(|c| c.is_alphanumeric() || " ._-".contains(c))
    {
        return None;
    }
    let parent = open(
        root,
        OFlags::RDONLY | OFlags::DIRECTORY | OFlags::NOFOLLOW | OFlags::CLOEXEC,
        Mode::empty(),
    )
    .ok()?;
    mkdirat(&parent, name, Mode::RWXU).ok()?;
    let (key, value) = identity(root, folder)?;
    private_file::write(dir, &key, value.as_bytes()).ok()?;
    Some(())
}

impl Policy {
    pub(crate) fn prepare_launch(
        &self,
        project: Uuid,
        launch: &LaunchParameters,
        targets: &[Target],
    ) -> Result<agent_threads::drive::Mode, Refusal> {
        if let Some(root) = self.workspace.as_deref()
            && launch.folder.parent() == Some(root)
            && !registered(&self.dir, root, &launch.folder)
        {
            if launch.unattended
                || launch.session.is_some()
                || launch.access != agent_threads::drive::Mode::Ask
            {
                return Err(Refusal::TargetUnavailable);
            }
            let mut parent = launch.clone();
            root.clone_into(&mut parent.folder);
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
        std::fs::rename(&child, root.join("old")).unwrap();
        std::os::unix::fs::symlink(root.join("old"), &child).unwrap();
        assert!(!registered(&dir, &root, &child));
        assert!(create(&dir, &root, &child).is_none());
    }
}
