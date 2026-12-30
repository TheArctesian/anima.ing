//! Plain directories in place of subvolumes, with a drive size and a chosen failure.
use crate::{
    Error, Result,
    reserve::Space,
    volumes::{Count, Names, Place, Snapshot, Volumes, path_of},
};
use rustix::fs::{AtFlags, Stat, renameat, statat};
use std::{
    cell::{Cell, RefCell},
    collections::{HashMap, HashSet},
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

pub struct State {
    pub limits: RefCell<HashMap<PathBuf, u64>>,
    pub used: Cell<Option<u64>>,
    pub counts_right: Cell<bool>,
    pub free: Cell<u64>,
    pub open: RefCell<HashMap<PathBuf, bool>>,
    pub shared: RefCell<Vec<PathBuf>>,
    pub writable: RefCell<HashMap<PathBuf, bool>>,
    /// The inodes of the volumes that someone made inside a folder.
    tops: RefCell<HashSet<u64>>,
    /// The inodes of the volumes that their owner made read-only.
    locked: RefCell<HashSet<u64>>,
    /// Deletes that a power loss undoes: the volume and where its files wait.
    uncommitted: RefCell<Vec<(PathBuf, PathBuf)>>,
    trash: tempfile::TempDir,
    /// What one volume holds, in place of `used`.
    pub holds: RefCell<HashMap<PathBuf, u64>>,
    /// What only this volume holds. The drive gets it back after the delete.
    pub alone: RefCell<HashMap<PathBuf, u64>>,
    /// Whether the counts tell what only one volume holds.
    pub counts_alone: Cell<bool>,
    /// So many looks still find a deleted volume.
    pub slow: Cell<u32>,
    clearing: RefCell<Vec<Clearing>>,
    /// Given back, and counted as free after the next commit.
    given_back: Cell<u64>,
    /// Deleted volumes of other programs.
    pub others: RefCell<Vec<u64>>,
    pub brings_over: Cell<bool>,
    pub backs_up: Cell<bool>,
    /// How many times all counts were read.
    pub looks: Cell<u32>,
    /// What cannot be written while this file holds the last space: the file, and what is in the
    /// place of the new record.
    pub full: RefCell<Option<(PathBuf, PathBuf)>>,
    /// A name that comes after each look at its directory.
    pub late: Cell<&'static str>,
    /// No volume can be deleted.
    pub keeps: Cell<bool>,
    /// The step that fails.
    pub fails: Cell<&'static str>,
}

struct Clearing {
    volume: u64,
    bytes: u64,
    looks: u32,
}

impl std::ops::Deref for Trial {
    type Target = State;
    fn deref(&self) -> &State {
        &self.0
    }
}

impl Trial {
    pub fn new() -> Self {
        Self(Rc::new(State {
            limits: RefCell::default(),
            used: Cell::new(Some(0)),
            counts_right: Cell::new(true),
            free: Cell::new(100 * GIB),
            open: RefCell::default(),
            shared: RefCell::default(),
            writable: RefCell::default(),
            tops: RefCell::default(),
            locked: RefCell::default(),
            uncommitted: RefCell::default(),
            trash: tempfile::tempdir().unwrap(),
            holds: RefCell::default(),
            alone: RefCell::default(),
            counts_alone: Cell::new(true),
            slow: Cell::new(0),
            clearing: RefCell::default(),
            given_back: Cell::new(0),
            others: RefCell::default(),
            brings_over: Cell::new(false),
            backs_up: Cell::new(false),
            looks: Cell::new(0),
            full: RefCell::default(),
            late: Cell::new(""),
            keeps: Cell::new(false),
            fails: Cell::new(""),
        }))
    }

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

    fn share(&self, directory: &Path) -> Result<()> {
        self.step("share")?;
        self.shared.borrow_mut().push(fs::canonicalize(directory)?);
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
