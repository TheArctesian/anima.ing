//! Existing folders are browseable only beneath a manually offered private
//! root with an exact local grant and unscoped transcript sharing. They never
//! become registered enrollment projects as a result of browsing.
use super::{Policy, Target, private_file, real};
use agent_threads::project::phone::{DEPTH, component, workspace_name};
use std::path::{Path, PathBuf};

impl Policy {
    pub(super) fn may_browse(&self, root: &Path) -> bool {
        self.workspace.is_none()
            && self.starts_enabled()
            && root.parent().is_some()
            && root != self.user
            && !self.user.starts_with(root)
            && !self.dir.starts_with(root)
            && !root.starts_with(&self.dir)
            && self.roots.iter().any(|path| path == root)
            && self
                .settings
                .targets
                .iter()
                .any(|target| target.folder == root)
            && private_file::folder_private(root).unwrap_or(false)
            && self.publishable(root)
    }

    pub(super) fn visible_child(&self, root: &Path, child: &Path) -> bool {
        if !self.may_browse(root) {
            return false;
        }
        let Ok(relative) = child.strip_prefix(root) else {
            return false;
        };
        if !(1..=DEPTH).contains(&relative.components().count()) {
            return false;
        }
        let mut cursor = root.to_owned();
        for part in relative {
            let Some(name) = part.to_str() else {
                return false;
            };
            cursor.push(part);
            if !component(name)
                || workspace_name(name)
                || real(&cursor).as_ref() != Some(&cursor)
                || !private_file::folder_private(&cursor).unwrap_or(false)
                || !self.publishable(&cursor)
            {
                return false;
            }
        }
        cursor.as_os_str() == child.as_os_str()
    }

    pub(super) fn browse(&self, root: &Path) -> Vec<PathBuf> {
        if !self.may_browse(root) {
            return Vec::new();
        }
        let mut pending = std::collections::VecDeque::from([root.to_owned()]);
        let mut folders = Vec::new();
        while let Some(base) = pending.pop_front() {
            if folders.len() >= 24 {
                break;
            }
            let mut paths: Vec<_> = base
                .read_dir()
                .into_iter()
                .flatten()
                .take(256)
                .flatten()
                .map(|entry| entry.path())
                .filter(|path| self.visible_child(root, path))
                .take(24 - folders.len())
                .collect();
            paths.sort();
            pending.extend(paths.iter().cloned());
            folders.extend(paths);
        }
        folders
    }

    pub(super) fn existing(&self, target: &Target, path: &Path) -> bool {
        self.settings.targets.contains(target) && self.visible_child(&target.folder, path)
    }
}
