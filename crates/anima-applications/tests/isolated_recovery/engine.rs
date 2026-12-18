//! A synthetic machine for the disposable tests of task H175: places that hold files, the free
//! bytes of two file systems, one Compose project and the faults that a test sets. It runs no
//! Docker and writes no disk.

use std::collections::BTreeMap;

use super::transfer::Manifest;

pub(crate) type Files = BTreeMap<String, Vec<u8>>;

/// Where files are: a named volume of the engine, or a folder below the folder of the
/// application (`binds/<name>`, `copies/<key>`, `restores/<attempt>/<key>`).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Place {
    Volume(String),
    Folder(String),
}

impl Place {
    pub(crate) fn volume(name: &str) -> Self {
        Self::Volume(name.to_owned())
    }

    pub(crate) fn folder(path: &str) -> Self {
        Self::Folder(path.to_owned())
    }

    const fn on_engine(&self) -> bool {
        matches!(self, Self::Volume(_))
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Tree {
    /// The label of the restore attempt that made the place, when one did.
    pub(crate) attempt: Option<String>,
    pub(crate) files: Files,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Project {
    pub(crate) running: bool,
    pub(crate) digests: String,
    /// The mounts of the project, by their key in the Compose file.
    pub(crate) mounts: BTreeMap<String, Place>,
}

/// What goes wrong during a copy. Each member is off by default.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Faults {
    /// The copy command ends with an error before it writes file number `n` (from 0).
    pub(crate) fail_after: Option<usize>,
    /// A different writer takes these bytes of the destination file system after the first file.
    pub(crate) taken_mid_copy: u64,
    /// The copy writes this file with one byte changed and the same length.
    pub(crate) changed_file: Option<&'static str>,
    /// The copy leaves out this file and reports no error.
    pub(crate) lost_file: Option<&'static str>,
    /// The engine gives no size for a volume and no free space for its file system (an engine
    /// in a virtual machine, or a driver that is not `local`).
    pub(crate) unmeasured: bool,
}

/// Why a copy stopped before its end.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Stop {
    NoSpace,
    Timeout,
    Failed,
}

/// The record `restores/<attempt>.json` of the proposed isolated restore.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Attempt {
    Started,
    Verified,
    Failed,
}

pub(crate) struct Engine {
    pub(crate) trees: BTreeMap<Place, Tree>,
    /// The created containers that a restore copies through, by the label of their attempt,
    /// each with the place that it mounts. They never start.
    pub(crate) helpers: BTreeMap<String, Vec<Place>>,
    /// The free bytes of the file system that holds the volumes of the engine.
    pub(crate) free_volumes: u64,
    /// The free bytes of the file system that holds the folder of the application.
    pub(crate) free_folders: u64,
    pub(crate) project: Project,
    /// The digests of the kept version (`keep` 1).
    pub(crate) kept: Option<String>,
    /// `copies.json` of the one copy of the data.
    pub(crate) manifest: Option<Manifest>,
    pub(crate) attempts: BTreeMap<String, Attempt>,
    pub(crate) faults: Faults,
    /// The clock: one tick for each file that a copy writes.
    pub(crate) ticks: u64,
    pub(crate) written: usize,
    /// How many times a model stopped the project.
    pub(crate) stops: usize,
}

impl Engine {
    pub(crate) fn tree(&self, place: &Place) -> Files {
        self.trees
            .get(place)
            .map_or_default(|tree| tree.files.clone())
    }

    /// The bytes of the files of a place, as the engine gives them.
    pub(crate) fn size(&self, place: &Place) -> Option<u64> {
        if self.faults.unmeasured && place.on_engine() {
            return None;
        }
        Some(
            self.tree(place)
                .values()
                .map(|bytes| bytes.len() as u64)
                .sum(),
        )
    }

    /// The free bytes of the file system of a place, when the program can measure it.
    pub(crate) fn free(&self, place: &Place) -> Option<u64> {
        match place {
            Place::Volume(_) if self.faults.unmeasured => None,
            Place::Volume(_) => Some(self.free_volumes),
            Place::Folder(_) => Some(self.free_folders),
        }
    }

    pub(crate) fn free_of(&mut self, place: &Place) -> &mut u64 {
        match place {
            Place::Volume(_) => &mut self.free_volumes,
            Place::Folder(_) => &mut self.free_folders,
        }
    }

    /// `docker volume create`: Docker returns an existing volume of the name and changes nothing.
    pub(crate) fn create_volume(&mut self, name: &str, attempt: &str) {
        self.trees
            .entry(Place::volume(name))
            .or_insert_with(|| Tree {
                attempt: Some(attempt.to_owned()),
                files: Files::new(),
            });
    }

    /// Makes a folder; false when the path is already there.
    pub(crate) fn create_folder(&mut self, place: &Place, attempt: Option<&str>) -> bool {
        if self.trees.contains_key(place) {
            return false;
        }
        let tree = Tree {
            attempt: attempt.map(str::to_owned),
            files: Files::new(),
        };
        self.trees.insert(place.clone(), tree);
        true
    }

    /// Writes one file. When the file system is full, the part that fits stays: partial data.
    pub(crate) fn write(
        &mut self,
        place: &Place,
        path: &str,
        mut bytes: Vec<u8>,
    ) -> Result<(), Stop> {
        let free = self.free_of(place);
        let fits = usize::try_from(*free).unwrap_or(usize::MAX);
        let full = bytes.len() > fits;
        bytes.truncate(fits);
        *free -= bytes.len() as u64;
        self.ticks += 1;
        self.written += 1;
        self.trees
            .entry(place.clone())
            .or_default()
            .files
            .insert(path.to_owned(), bytes);
        if full { Err(Stop::NoSpace) } else { Ok(()) }
    }

    pub(crate) fn empty(&mut self, place: &Place) {
        let freed = self.size_on_disk(place);
        *self.free_of(place) += freed;
        if let Some(tree) = self.trees.get_mut(place) {
            tree.files.clear();
        }
    }

    /// `docker volume rm` or the removal of a folder. Docker refuses to remove a volume that a
    /// container mounts, also a container that never started: the volume then stays.
    pub(crate) fn remove(&mut self, place: &Place) {
        let in_use =
            place.on_engine() && self.helpers.values().flatten().any(|mount| mount == place);
        if in_use {
            return;
        }
        let freed = self.size_on_disk(place);
        *self.free_of(place) += freed;
        self.trees.remove(place);
    }

    /// `docker container create` with the label of the attempt and one mount.
    pub(crate) fn create_helper(&mut self, attempt: &str, mount: &Place) {
        self.helpers
            .entry(attempt.to_owned())
            .or_default()
            .push(mount.clone());
    }

    /// `docker container rm` of each container with the label of the attempt.
    pub(crate) fn remove_helpers(&mut self, attempt: &str) {
        self.helpers.remove(attempt);
    }

    /// Moves the files of one folder to a new path, as one rename on the same file system.
    pub(crate) fn rename(&mut self, from: &Place, to: &Place) {
        if let Some(tree) = self.trees.remove(from) {
            self.trees.insert(to.clone(), tree);
        }
    }

    pub(crate) fn stop(&mut self) {
        self.project.running = false;
        self.stops += 1;
    }

    pub(crate) fn start(&mut self, digests: &str) {
        digests.clone_into(&mut self.project.digests);
        self.project.running = true;
    }

    fn size_on_disk(&self, place: &Place) -> u64 {
        self.tree(place)
            .values()
            .map(|bytes| bytes.len() as u64)
            .sum()
    }
}
