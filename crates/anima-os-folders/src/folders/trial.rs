//! Plain directories in place of subvolumes, with a drive size and a chosen failure.
mod state;

use crate::{
    Error, Result,
    reserve::Space,
    volumes::{Count, Names, Place, Snapshot, Volumes, path_of},
};
use rustix::fs::{AtFlags, Stat, renameat, statat};
use state::{Clearing, State};
use std::{
    collections::HashMap,
    ffi::CString,
    fs, io,
    os::{
        fd::BorrowedFd,
        unix::{
            ffi::OsStrExt as _,
            fs::{MetadataExt as _, symlink},
        },
    },
    path::{Path, PathBuf},
    rc::Rc,
};

pub const GIB: u64 = 1 << 30;

#[derive(Clone)]
pub struct Trial(Rc<State>);

impl std::ops::Deref for Trial {
    type Target = State;
    fn deref(&self) -> &State {
        &self.0
    }
}

impl Trial {
    /// What an application does with one system call.
    pub fn nest(&self, volume: &Path) {
        fs::create_dir(volume).unwrap();
        let inode = fs::metadata(volume).unwrap().ino();
        self.tops.borrow_mut().insert(inode);
    }

    pub fn lock(&self, volume: &Path) {
        let inode = fs::metadata(volume).unwrap().ino();
        self.locked.borrow_mut().insert(inode);
    }

    pub fn power_loss(&self) {
        for (volume, kept) in self.uncommitted.take() {
            let back = fs::metadata(&kept).unwrap().ino();
            self.clearing
                .borrow_mut()
                .retain(|gone| gone.volume != back);
            self.given_back.take();
            fs::create_dir_all(volume.parent().unwrap()).unwrap();
            fs::rename(kept, volume).unwrap();
        }
    }

    fn copy(&self, from: &Path, to: &Path) -> io::Result<()> {
        fs::create_dir(to)?;
        for entry in fs::read_dir(from)? {
            let (path, to) = (entry.as_ref().unwrap().path(), to.join(entry?.file_name()));
            let meta = fs::symlink_metadata(&path)?;
            if meta.is_symlink() {
                symlink(fs::read_link(path)?, to)?;
            } else if !meta.is_dir() {
                fs::copy(path, to)?;
            } else if self.tops.borrow().contains(&meta.ino()) {
                fs::create_dir(to)?;
            } else {
                self.copy(&path, &to)?;
            }
        }
        Ok(())
    }

    fn holds_volume(&self, directory: &Path) -> io::Result<bool> {
        for entry in fs::read_dir(directory)? {
            let path = entry?.path();
            let meta = fs::symlink_metadata(&path)?;
            let top = self.tops.borrow().contains(&meta.ino());
            if meta.is_dir() && (top || self.holds_volume(&path)?) {
                return Ok(true);
            }
        }
        Ok(false)
    }

    fn step(&self, name: &'static str) -> Result<()> {
        if self.fails.get() == name {
            return Err(Error::Storage(name));
        }
        Ok(())
    }
}

fn path(place: Place<'_>) -> io::Result<PathBuf> {
    let name = std::ffi::OsStr::from_bytes(place.name.to_bytes());
    Ok(fs::read_link(path_of(place.directory))?.join(name))
}

impl Volumes for Trial {
    fn create(&self, volume: &Path) -> Result<()> {
        self.step("create")?;
        fs::create_dir(volume)?;
        self.tops.borrow_mut().insert(fs::metadata(volume)?.ino());
        Ok(())
    }

    fn snapshot(&self, from: &Path, to: &Path, kind: Snapshot) -> Result<()> {
        self.step("snapshot")?;
        if let Some(wait) = &*self.before_snapshot.borrow() {
            wait();
        }
        self.copy(from, to)?;
        let writable = kind == Snapshot::Writable;
        self.writable.borrow_mut().insert(to.into(), writable);
        Ok(())
    }

    fn delete(&self, volume: &Path) -> Result<()> {
        self.step("delete")?;
        if self.keeps.get() || self.holds_volume(volume)? {
            return Err(Error::Storage("delete"));
        }
        let mut uncommitted = self.uncommitted.borrow_mut();
        let kept = self.trash.path().join(uuid::Uuid::now_v7().to_string());
        self.clearing.borrow_mut().push(Clearing {
            volume: fs::metadata(volume)?.ino(),
            bytes: self.alone.borrow().get(volume).copied().unwrap_or(0),
            looks: self.slow.get(),
        });
        fs::rename(volume, &kept)?;
        uncommitted.push((volume.into(), kept));
        Ok(())
    }

    fn nested(&self, volume: &Path) -> Result<bool> {
        self.step("nested")?;
        Ok(self.holds_volume(volume)?)
    }

    fn is_volume(&self, directory: &Stat) -> bool {
        self.tops.borrow().contains(&directory.st_ino)
    }

    /// All names are read at once, so that none that comes later is among them on any drive.
    fn names(&self, directory: BorrowedFd<'_>) -> Result<Names> {
        let mut names = Vec::new();
        for entry in fs::read_dir(path_of(directory))? {
            let name = entry?.file_name();
            if name != self.late.get() {
                names.push(Ok(CString::new(name.as_bytes()).unwrap()));
            }
        }
        Ok(Box::new(names.into_iter()))
    }

    fn unlock(&self, volume: BorrowedFd<'_>) -> Result<()> {
        let inode = rustix::fs::fstat(volume).map_err(io::Error::from)?.st_ino;
        self.locked.borrow_mut().remove(&inode);
        Ok(())
    }

    fn move_volume(&self, from: Place<'_>, to: Place<'_>) -> Result<()> {
        self.step("move")?;
        let parent = rustix::fs::fstat(from.directory).map_err(io::Error::from)?;
        let volume = statat(from.directory, from.name, AtFlags::SYMLINK_NOFOLLOW);
        let volume = volume.map_err(io::Error::from)?;
        if [parent, volume]
            .iter()
            .any(|stat| self.locked.borrow().contains(&stat.st_ino))
        {
            return Err(io::Error::from(io::ErrorKind::ReadOnlyFilesystem).into());
        }
        let moved = renameat(from.directory, from.name, to.directory, to.name);
        moved.map_err(io::Error::from)?;
        let mut writable = self.writable.borrow_mut();
        if let Some(kind) = writable.remove(&path(from)?) {
            writable.insert(path(to)?, kind);
        }
        Ok(())
    }

    fn flush(&self) -> Result<bool> {
        self.step("flush")?;
        self.flushes.set(self.flushes.get() + 1);
        if let Some(left) = self.writes.get().checked_sub(1) {
            self.writes.set(left);
            return Ok(false);
        }
        self.commit().map(|()| true)
    }

    fn commit(&self) -> Result<()> {
        self.step("commit")?;
        self.uncommitted.take();
        if let Some((spare, block)) = &*self.full.borrow()
            && !spare.exists()
            && block.exists()
        {
            fs::remove_dir(block)?;
        }
        self.free.set(self.free.get() + self.given_back.take());
        Ok(())
    }

    fn limit(&self, volume: &Path, bytes: u64) -> Result<()> {
        self.step("limit")?;
        self.limits.borrow_mut().insert(volume.into(), bytes);
        Ok(())
    }

    fn used(&self, volume: &Path) -> Option<u64> {
        if self.uncounted.borrow().as_deref() == Some(volume) {
            return None;
        }
        let holds = self.holds.borrow().get(volume).copied();
        holds.or(self.used.get())
    }

    fn alone(&self, volume: &Path) -> Option<u64> {
        let alone = self.alone.borrow().get(volume).copied();
        self.counts_alone.get().then(|| alone.unwrap_or(0))
    }

    fn counts(&self, volumes: Vec<PathBuf>) -> HashMap<PathBuf, Count> {
        self.looks.set(self.looks.get() + 1);
        let count = |volume: PathBuf| {
            let (used, alone) = (self.used(&volume)?, self.alone(&volume)?);
            Some((volume, Count { used, alone }))
        };
        volumes.into_iter().filter_map(count).collect()
    }

    fn number(&self, volume: &Path) -> Result<u64> {
        Ok(fs::metadata(volume)?.ino())
    }

    fn clearing(&self) -> Result<Vec<u64>> {
        self.step("clearing")?;
        let mut clearing = self.clearing.borrow_mut();
        clearing.retain_mut(|gone| {
            if gone.looks == 0 {
                self.given_back.set(self.given_back.get() + gone.bytes);
                return false;
            }
            gone.looks -= 1;
            true
        });
        let ours = clearing.iter().map(|gone| gone.volume);
        Ok(ours.chain(self.others.borrow().iter().copied()).collect())
    }

    fn runs(&self, units: &str) -> Result<bool> {
        self.step("runs")?;
        Ok(if units.starts_with("anima-backup") {
            self.backs_up.get()
        } else {
            self.brings_over.get()
        })
    }

    fn counts_right(&self) -> Result<bool> {
        Ok(self.counts_right.get())
    }

    fn share(&self, directory: &Path, top: bool) -> Result<()> {
        self.step("share")?;
        let directory = fs::canonicalize(directory)?;
        self.shared.borrow_mut().push((directory, top));
        Ok(())
    }

    fn enclose(&self, directory: &Path, open: bool) -> Result<()> {
        self.step("enclose")?;
        std::fs::metadata(directory)?;
        self.open.borrow_mut().insert(directory.into(), open);
        Ok(())
    }

    fn space(&self) -> Result<Space> {
        let (total, free) = (200 * GIB, self.free.get());
        Ok(Space { total, free })
    }
}
