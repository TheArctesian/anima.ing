//! What a test sets and reads on the fake drive.
use super::{GIB, Trial};
use std::{
    cell::{Cell, RefCell},
    collections::{HashMap, HashSet},
    path::PathBuf,
    rc::Rc,
};

pub struct State {
    pub limits: RefCell<HashMap<PathBuf, u64>>,
    pub used: Cell<Option<u64>>,
    pub counts_right: Cell<bool>,
    pub free: Cell<u64>,
    pub open: RefCell<HashMap<PathBuf, bool>>,
    /// Each shared directory, and whether it is the top of a folder.
    pub shared: RefCell<Vec<(PathBuf, bool)>>,
    pub writable: RefCell<HashMap<PathBuf, bool>>,
    /// The inodes of the volumes that someone made inside a folder.
    pub(super) tops: RefCell<HashSet<u64>>,
    /// The inodes of the volumes that their owner made read-only.
    pub(super) locked: RefCell<HashSet<u64>>,
    /// Deletes that a power loss undoes: the volume and where its files wait.
    pub(super) uncommitted: RefCell<Vec<(PathBuf, PathBuf)>>,
    pub(super) trash: tempfile::TempDir,
    /// What one volume holds, in place of `used`.
    pub holds: RefCell<HashMap<PathBuf, u64>>,
    /// A volume with no reliable count.
    pub uncounted: RefCell<Option<PathBuf>>,
    /// What only this volume holds. The drive gets it back after the delete.
    pub alone: RefCell<HashMap<PathBuf, u64>>,
    /// Whether the counts tell what only one volume holds.
    pub counts_alone: Cell<bool>,
    /// So many looks still find a deleted volume.
    pub slow: Cell<u32>,
    pub(super) clearing: RefCell<Vec<Clearing>>,
    /// Given back, and counted as free after the next commit.
    pub(super) given_back: Cell<u64>,
    /// Deleted volumes of other programs.
    pub others: RefCell<Vec<u64>>,
    pub brings_over: Cell<bool>,
    pub backs_up: Cell<bool>,
    /// So many looks find the drive still writing.
    pub writes: Cell<u32>,
    pub flushes: Cell<u32>,
    /// How many times all counts were read.
    pub looks: Cell<u32>,
    /// What cannot be written while this file holds the last space: the file, and what is in the
    /// place of the new record.
    pub full: RefCell<Option<(PathBuf, PathBuf)>>,
    /// A name that comes after each look at its directory.
    pub late: Cell<&'static str>,
    /// No volume can be deleted.
    pub keeps: Cell<bool>,
    /// What each snapshot waits for.
    pub before_snapshot: RefCell<Option<Box<dyn Fn()>>>,
    /// The step that fails.
    pub fails: Cell<&'static str>,
}

pub(super) struct Clearing {
    pub(super) volume: u64,
    pub(super) bytes: u64,
    pub(super) looks: u32,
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
            uncounted: RefCell::default(),
            alone: RefCell::default(),
            counts_alone: Cell::new(true),
            slow: Cell::new(0),
            clearing: RefCell::default(),
            given_back: Cell::new(0),
            others: RefCell::default(),
            brings_over: Cell::new(false),
            backs_up: Cell::new(false),
            writes: Cell::new(0),
            flushes: Cell::new(0),
            looks: Cell::new(0),
            full: RefCell::default(),
            late: Cell::new(""),
            keeps: Cell::new(false),
            before_snapshot: RefCell::default(),
            fails: Cell::new(""),
        }))
    }
}
