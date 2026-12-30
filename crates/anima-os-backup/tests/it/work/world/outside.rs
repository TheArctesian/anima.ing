//! The drives, the mounts and the shared folders of a test, as plain folders.
use std::{
    fs,
    os::unix::fs::{PermissionsExt as _, symlink},
    panic::resume_unwind,
    path::Path,
    sync::atomic::{AtomicU64, Ordering},
};

use anima_os_backup::{
    Failure, Reason,
    answer::Access,
    work::{FoundDrive, Host, People, Point, Shared, SharedFolder, Space},
};
use serde_json::Value;
use uuid::Uuid;

use super::{GIB, POWER_LOST, World};

/// With the times, which must come back too.
fn copy_tree(from: &Path, to: &Path) {
    fs::create_dir_all(to).unwrap();
    for entry in fs::read_dir(from).unwrap() {
        let entry = entry.unwrap();
        let (old, new) = (entry.path(), to.join(entry.file_name()));
        if old.is_symlink() {
            symlink(fs::read_link(old).unwrap(), new).unwrap();
        } else if old.is_dir() {
            copy_tree(&old, &new);
        } else {
            fs::copy(old, &new).unwrap();
            let time = entry.metadata().unwrap().modified().unwrap();
            fs::File::open(new).unwrap().set_modified(time).unwrap();
        }
    }
    let there = fs::metadata(from).unwrap();
    fs::set_permissions(to, there.permissions()).unwrap();
    let time = there.modified().unwrap();
    fs::File::open(to).unwrap().set_modified(time).unwrap();
}

impl World {
    /// One more step of the server, or the end of its program with nothing cleaned up. A step is
    /// each use of the clock, the drives and the shared folders.
    pub fn step(&self) {
        let now = |counter: &AtomicU64| {
            let left = counter.load(Ordering::Relaxed);
            counter.store(left.saturating_sub(1), Ordering::Relaxed);
            left == 1
        };
        if now(&self.removed_in) {
            let mut folders = self.folders.lock().unwrap();
            let mut present = folders.iter_mut().filter(|known| known.removed.is_none());
            if let Some(folder) = present.next() {
                folder.removed = Some(serde_json::json!({}));
            }
        }
        if now(&self.power_lost_in) {
            resume_unwind(Box::new(POWER_LOST));
        }
    }
}

impl World {
    fn require_not_stuck(&self) -> Result<(), Failure> {
        let stuck = self.stuck.load(Ordering::Relaxed);
        (!stuck).then_some(()).ok_or(Reason::Internal.into())
    }

    pub fn change_folder(&self, name: &str, change: impl FnOnce(&mut SharedFolder)) {
        let mut folders = self.folders.lock().unwrap();
        let mut named = folders.iter_mut().filter(|folder| folder.name == name);
        change(named.next().unwrap());
    }
}

impl Host for World {
    fn drives(&self) -> Result<Vec<FoundDrive>, Failure> {
        let mut drives = self.drives.lock().unwrap().clone();
        drives.retain(|drive| {
            drive
                .file_system
                .as_deref()
                .is_none_or(|name| self.present(name))
        });
        Ok(drives)
    }

    fn present(&self, file_system: &str) -> bool {
        self.root.join("by-uuid").join(file_system).exists()
    }

    fn mount(&self, file_system: &str, at: &Path, _access: Access) -> Result<(), Failure> {
        self.step();
        self.mounts.fetch_add(1, Ordering::Relaxed);
        if !self.present(file_system) {
            return Err(Reason::TargetAway.into());
        }
        fs::remove_dir(at).unwrap();
        symlink(self.drive(file_system), at).unwrap();
        Ok(())
    }

    fn show(&self, from: &Path, at: &Path) -> Result<(), Failure> {
        copy_tree(from, at);
        Ok(())
    }

    fn unmount(&self, at: &Path) -> Result<(), Failure> {
        if at.is_symlink() {
            fs::remove_file(at).unwrap();
        } else {
            fs::remove_dir_all(at).unwrap();
        }
        fs::create_dir(at).unwrap();
        Ok(())
    }

    fn space(&self, _folder: &Path) -> Result<Space, Failure> {
        Ok(Space {
            free: self.free.load(Ordering::Relaxed),
            total: 100 * GIB,
        })
    }

    fn apps(&self) -> Option<Vec<String>> {
        Some(vec!["jellyfin".into()])
    }
}

impl People for World {
    fn ask(&self, request: &Value) -> Result<Value, Failure> {
        self.step();
        self.asked.lock().unwrap().push(request.clone());
        let answer = self.answer.lock().unwrap().clone();
        (!answer.is_null())
            .then_some(answer)
            .ok_or(Reason::NeedsPerson.into())
    }
}

impl Shared for World {
    fn list(&self) -> Result<Vec<SharedFolder>, Failure> {
        self.step();
        Ok(self.folders.lock().unwrap().clone())
    }

    fn add_point(&self, point: &Point) -> Result<bool, Failure> {
        self.step();
        let known = self.list()?.into_iter().find(|folder| {
            // A folder in Removed gets no new point.
            folder.id == point.folder && folder.removed.is_none()
        });
        let known = known.ok_or(Reason::NeedsPerson)?;
        copy_tree(&known.path, &self.point_path(&known, point));
        self.step();
        Ok(!self.nested.load(Ordering::Relaxed))
    }

    fn remove_point(&self, point: &Point) -> Result<(), Failure> {
        self.step();
        let mut folders = self.list()?.into_iter();
        let known = folders.find(|known| known.id == point.folder);
        self.require_not_stuck()?;
        if let Some(known) = known {
            let _ = fs::remove_dir_all(self.point_path(&known, point));
        }
        Ok(())
    }

    fn create(&self, name: &str, limit_bytes: u64) -> Result<SharedFolder, Failure> {
        self.step();
        let mut folders = self.folders.lock().unwrap();
        if folders.iter().any(|folder| folder.name == name) {
            return Err(Reason::BadRequest.into());
        }
        let id = Uuid::now_v7();
        let folder = SharedFolder {
            id,
            name: name.into(),
            path: self.root.join("folders").join(id.to_string()).join("data"),
            limit_bytes,
            used_bytes: Some(1),
            removed: None,
            access: Vec::new(),
        };
        fs::create_dir_all(&folder.path).unwrap();
        fs::set_permissions(&folder.path, fs::Permissions::from_mode(0o770)).unwrap();
        folders.push(folder.clone());
        Ok(folder)
    }

    fn erase(&self, folder: Uuid) -> Result<(), Failure> {
        self.step();
        self.require_not_stuck()?;
        let mut folders = self.folders.lock().unwrap();
        folders.retain(|known| known.id != folder);
        let _ = fs::remove_dir_all(self.root.join("folders").join(folder.to_string()));
        Ok(())
    }
}
