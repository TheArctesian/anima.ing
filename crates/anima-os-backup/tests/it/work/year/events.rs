//! What goes wrong by chance, and what a person does about it.
use std::{path::PathBuf, sync::atomic::Ordering};

use anima_os_backup::work::Shared as _;
use chrono::TimeDelta;

use super::{
    super::world::{BLUE, GIB},
    Year,
    store::{Fault, Store, contents, plan},
};

impl Year {
    /// Trouble in the middle of the next call. Says whether there is some.
    pub fn trouble(&mut self) -> bool {
        let power = self.chance.one_in(12);
        if power {
            let step = 1 + self.chance.below(60);
            self.world.power_lost_in.store(step, Ordering::Relaxed);
        }
        let fault = self.chance.one_in(12);
        if fault {
            let faults = [
                Fault::Before,
                Fault::After,
                Fault::Full,
                Fault::Busy,
                Fault::AwayBefore,
                Fault::AwayAfter,
            ];
            let fault = faults[usize::try_from(self.chance.below(6)).unwrap()];
            plan(&self.bin(), Some((self.chance.below(16), fault)));
        }
        // A copy goes on then, so this is no trouble.
        if self.chance.one_in(20) {
            let step = 1 + self.chance.below(60);
            self.world.removed_in.store(step, Ordering::Relaxed);
        }
        power || fault
    }

    /// What changes for days, and what a person does about it.
    pub fn events(&mut self) {
        if self.plugged() {
            if self.chance.one_in(40) {
                self.world.unplug(BLUE);
            }
        } else if self.chance.one_in(4) {
            self.world.plug_again(BLUE);
            if self.chance.one_in(4) {
                self.change_store(Store::change_keys);
                self.truth.keys_changed();
            }
        }
        if self.world.free.load(Ordering::Relaxed) < 10 * GIB {
            if self.chance.one_in(3) {
                self.world.free.store(100 * GIB, Ordering::Relaxed);
            }
        } else if self.chance.one_in(50) {
            self.world.free.store(9 * GIB, Ordering::Relaxed);
        }
        let nested = self.world.nested.load(Ordering::Relaxed);
        if self.chance.one_in(if nested { 8 } else { 60 }) {
            self.world.nested.store(!nested, Ordering::Relaxed);
        }
        if !self.wrong.is_zero() {
            if self.chance.one_in(2) {
                self.set_clock(TimeDelta::zero());
            }
        } else if self.chance.one_in(60) {
            let wrong = self.chance.days(800) - TimeDelta::days(400);
            self.set_clock(wrong);
        }
        let stuck = self.world.stuck.load(Ordering::Relaxed);
        if self.chance.one_in(if stuck { 5 } else { 40 }) {
            self.world.stuck.store(!stuck, Ordering::Relaxed);
        }
        self.damage();
        self.change_files();
        self.empty_removed();
    }

    /// A person puts the folders in Removed back, or erases one and makes another.
    fn empty_removed(&mut self) {
        let folders = self.world.list().unwrap().into_iter();
        let removed: Vec<_> = folders.filter(|folder| folder.removed.is_some()).collect();
        for folder in removed {
            if self.chance.one_in(8) {
                self.put_back();
            } else if self.chance.one_in(8) && self.world.erase(folder.id).is_ok() {
                let name = format!("Folder of {}", self.world.now());
                self.world.folder(&name, &[("a", "a")]);
            }
        }
    }

    pub fn put_back(&self) {
        for folder in self.world.list().unwrap() {
            self.world
                .change_folder(&folder.name, |folder| folder.removed = None);
        }
    }

    fn damage(&mut self) {
        let store = self.store();
        if !store.damaged.is_empty() {
            if self.chance.one_in(10) {
                self.change_store(|store| store.damaged.clear());
                self.test(true);
            }
            return;
        }
        let texts: Vec<_> = store
            .copies
            .iter()
            .flat_map(|copy| copy.files.values())
            .collect();
        if !texts.is_empty() && self.chance.one_in(60) {
            let one = usize::try_from(self.chance.below(texts.len() as u64)).unwrap();
            let id = contents(texts[one]);
            self.change_store(|store| {
                store.damaged.insert(id);
            });
        }
    }

    fn change_files(&mut self) {
        for folder in self.folders() {
            if self.chance.one_in(4) {
                let text = self.chance.below(1000).to_string();
                std::fs::write(folder.join("a"), text).unwrap();
            }
        }
    }

    fn folders(&self) -> Vec<PathBuf> {
        let folders = self.world.list().unwrap().into_iter();
        folders.map(|folder| folder.path).collect()
    }
}
