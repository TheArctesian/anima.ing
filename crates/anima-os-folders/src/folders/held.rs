//! What the restore points hold that no present file does, from the counts of the drive.
//!
//! The counts tell what one volume holds, and not which others hold the same. When it is not sure,
//! no point goes for it, and nobody is told that the points hold nothing.
use super::Folders;
use crate::{
    record::{Folder, Point},
    retention,
    volumes::{Count, Volumes},
};
use std::{collections::HashMap, path::PathBuf};

#[derive(Default)]
pub(super) struct Held {
    /// At least so many bytes come back when all daily points go that may go.
    pub may_go: u64,
    /// So many bytes can be in restore points and in no present file. All when it is not known.
    pub stays: u64,
}

type Counts = HashMap<PathBuf, Count>;

impl<V: Volumes> Folders<V> {
    pub(super) fn held(&self, now: u64) -> Held {
        let folders = self.record.folders.iter();
        let folders = folders.filter(|folder| !folder.erase_began() && !folder.points.is_empty());
        let folders: Vec<_> = folders.collect();
        let volumes = folders.iter().flat_map(|folder| {
            let points = folder.points.iter();
            let points = points.map(|point| self.point_path(folder.id, point.id));
            points.chain([self.files(folder.id)])
        });
        let counts = self.volumes.counts(volumes.collect());
        let mut sum = Held::default();
        for folder in folders {
            let held = self.held_in(folder, &counts, now);
            sum.may_go = sum.may_go.saturating_add(held.may_go);
            sum.stays = sum.stays.saturating_add(held.stays);
        }
        sum
    }

    fn held_in(&self, folder: &Folder, counts: &Counts, now: u64) -> Held {
        let go = match self.is_copied(folder, now) {
            Ok(false) => retention::removable(&folder.points, now),
            _ => Vec::new(),
        };
        let of = |point: &Point| Volume {
            count: counts.get(&self.point_path(folder.id, point.id)).copied(),
            goes: go.iter().any(|(id, _)| *id == point.id),
        };
        let points: Vec<_> = folder.points.iter().map(of).collect();
        let alone = |points: &mut dyn Iterator<Item = &Volume>| {
            let alone = points.filter_map(|point| Some(point.count?.alone));
            alone.fold(0, u64::saturating_add)
        };
        let mut held = Held {
            may_go: alone(&mut points.iter().filter(|point| point.goes)),
            stays: u64::MAX,
        };
        let known: Option<Vec<_>> = points.iter().map(Volume::used).collect();
        if let (Some(files), Some(known)) = (counts.get(&self.files(folder.id)), known) {
            let largest = known.into_iter().max().unwrap_or(0);
            held.stays = alone(&mut points.iter()).max(largest.saturating_sub(files.used));
        }
        // Another folder can hold the same bytes, and nothing tells which.
        if folder.shares_bytes {
            return held;
        }
        let only = (0..points.len()).filter_map(|place| only_in_going(&points, place));
        held.may_go = held.may_go.max(only.max().unwrap_or(0));
        held
    }
}

struct Volume {
    count: Option<Count>,
    goes: bool,
}

impl Volume {
    fn used(&self) -> Option<u64> {
        Some(self.count?.used)
    }
}

/// The bytes of this point that no volume holds that stays.
///
/// A file that is gone does not come back by itself. So what a point shares with any volume that
/// stays, it shares with the nearest one before it or after it. The newest point stays, so the
/// present files hold nothing more of an older one.
fn only_in_going(points: &[Volume], place: usize) -> Option<u64> {
    let point = points[place].goes.then_some(&points[place])?;
    let stays = |point: &&Volume| !point.goes;
    let before = points[..place].iter().rev().find(stays);
    let before = before.map_or(Some(0), Volume::used)?;
    let after = points[place..].iter().find(stays)?.used()?;
    Some(point.used()?.saturating_sub(before.saturating_add(after)))
}
