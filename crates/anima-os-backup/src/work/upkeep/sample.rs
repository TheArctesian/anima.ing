//! Files of a large thing for one test, chosen by chance, so that each test takes others.
use std::{
    collections::{BTreeMap, hash_map::RandomState},
    hash::BuildHasher as _,
};

use crate::restic::{Entry, Restored};

/// Each file is one argument of restic.
const FILES: usize = 200;

#[derive(Debug, Clone, Copy)]
pub(super) struct Limits {
    /// Enough for a sample.
    pub enough: u64,
    /// The most that may come back when the last file goes over `enough`.
    pub most: u64,
}

/// Holds no more than the chosen files, however many it is offered.
pub(super) struct Sample {
    limits: Limits,
    chance: RandomState,
    chosen: BTreeMap<(u64, String), u64>,
    bytes: u64,
}

impl Sample {
    pub fn new(limits: Limits) -> Self {
        Self {
            limits,
            chance: RandomState::new(),
            chosen: BTreeMap::new(),
            bytes: 0,
        }
    }

    pub fn offer(&mut self, entry: &Entry) {
        let fits = entry.size <= self.limits.most.saturating_sub(self.limits.enough);
        // restic writes a name that is not Unicode with this sign, so no pattern can find it.
        let named = !entry.path.contains(char::REPLACEMENT_CHARACTER);
        if entry.kind != "file" || !fits || !named {
            return;
        }
        let place = self.chance.hash_one(&entry.path);
        self.chosen.insert((place, entry.path.clone()), entry.size);
        self.bytes += entry.size;
        while let Some(last) = self.chosen.last_entry() {
            let without = self.bytes - last.get();
            if self.limits.enough > 0 && without < self.limits.enough && self.chosen.len() <= FILES
            {
                break;
            }
            self.chosen.pop_last();
            self.bytes = without;
        }
    }

    /// The paths below `top`, and what a restore of them must leave.
    pub fn taken(self, top: &str) -> (Vec<String>, Restored) {
        let expected = Restored {
            files: self.chosen.len() as u64,
            bytes: self.bytes,
        };
        let paths = self.chosen.into_keys();
        let below = paths.filter_map(|(_, path)| path.strip_prefix(top).map(str::to_owned));
        (below.collect(), expected)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn taken(sizes: &[u64], limits: Limits) -> (Vec<String>, Restored) {
        let mut sample = Sample::new(limits);
        for (index, size) in sizes.iter().enumerate() {
            sample.offer(&Entry {
                name: index.to_string(),
                path: format!("/files/{index}"),
                kind: "file".into(),
                size: *size,
            });
        }
        sample.taken("/files")
    }

    #[test]
    fn a_sample_is_bounded_and_changes() {
        let limits = Limits {
            enough: 50,
            most: 100,
        };
        let (first, back) = taken(&[10; 1000], limits);
        assert_eq!((first.len(), back.files, back.bytes), (5, 5, 50));
        assert_ne!(taken(&[10; 1000], limits).0, first);
        assert_eq!(taken(&[0; 1000], limits).0.len(), FILES);
    }

    #[test]
    fn a_large_file_can_be_in_it_but_not_one_that_does_not_fit() {
        let limits = Limits {
            enough: 50,
            most: 100,
        };
        let (paths, back) = taken(&[51, 50, 51], limits);
        assert_eq!((paths, back.bytes), (vec!["/1".to_owned()], 50));
        for _ in 0..50 {
            assert!(taken(&[50, 49, 48, 3], limits).1.bytes <= limits.most);
        }
        let none = Limits { enough: 0, most: 0 };
        assert_eq!(taken(&[0, 1], none).0, Vec::<String>::new());
    }
}
