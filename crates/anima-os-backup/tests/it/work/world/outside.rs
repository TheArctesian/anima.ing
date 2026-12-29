//! The drives, the mounts and the shared folders of a test, as plain folders.
use std::{
    fs,
    os::unix::fs::{PermissionsExt as _, symlink},
    panic::resume_unwind,
    path::Path,
    process::Command,
    sync::atomic::Ordering,
};

use anima_os_backup::{
    Failure, Reason,
    answer::Access,
    work::{FoundDrive, Host, Point, Shared, SharedFolder, Space},
};
use uuid::Uuid;

use super::{GIB, POWER_LOST, World};

fn copy_tree(from: &Path, to: &Path) {
    fs::create_dir_all(to).unwrap();
    let from = from.join(".");
    let ended = Command::new("cp").arg("-Rp").arg(from).arg(to).status();
    assert!(ended.unwrap().success());
}

impl World {
    /// One more step of the server, or the end of its program with nothing cleaned up. A step is
    /// each use of the clock, the drives and the shared folders.
    pub fn step(&self) {
        let left = self.power_lost_in.load(Ordering::Relaxed);
        self.power_lost_in
            .store(left.saturating_sub(1), Ordering::Relaxed);
        if left == 1 {
            resume_unwind(Box::new(POWER_LOST));
        }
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

impl Shared for World {
    fn list(&self) -> Result<Vec<SharedFolder>, Failure> {
        self.step();
        Ok(self.folders.lock().unwrap().clone())
    }

    fn add_point(&self, folder: Uuid) -> Result<Point, Failure> {
        self.step();
        let known = self.list()?.into_iter().find(|known| known.id == folder);
        let point = Point {
            folder,
            point: Uuid::now_v7(),
        };
        let known = known.unwrap();
        copy_tree(&known.path, &self.point_path(&known, &point));
        Ok(point)
    }

    fn is_complete(&self, _point: &Point) -> Result<bool, Failure> {
        self.step();
        Ok(!self.nested.load(Ordering::Relaxed))
    }

    fn remove_point(&self, point: &Point) -> Result<(), Failure> {
        self.step();
        let known = self
            .list()?
            .into_iter()
            .find(|known| known.id == point.folder);
        let _ = fs::remove_dir_all(self.point_path(&known.unwrap(), point));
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
        let mut folders = self.folders.lock().unwrap();
        folders.retain(|known| known.id != folder);
        let _ = fs::remove_dir_all(self.root.join("folders").join(folder.to_string()));
        Ok(())
    }
}
