//! Which restore points stay: of the daily ones 7 days and 4 weeks, and all that a person made.
use crate::record::{Point, PointKind};
use uuid::Uuid;

const DAY: u64 = 86_400;
const DAILY: usize = 7;
const WEEKLY: usize = 4;
/// What a person erased by mistake is often missed within two days.
const YOUNG: u64 = 2 * DAY;

/// Days and weeks (from Monday) in UTC, so that a change of time zone never drops a point.
pub fn day(seconds: u64) -> u64 {
    seconds / DAY
}

fn week(seconds: u64) -> u64 {
    // 1 January 1970 was a Thursday.
    (day(seconds) + 3) / 7
}

pub fn made_today(points: &[Point], now: u64) -> bool {
    // Only the last one of the record: an earlier one can have a wrong date.
    let last = daily(points).next_back();
    last.is_some_and(|(_, created_at)| day(created_at) == day(now))
}

/// The daily points that no rule keeps. The rules count the points that exist, not the days that
/// passed, so a server that was off for a month loses nothing when it starts. The order of the
/// record tells which ones are the newest. So points of a clock that was ahead go in their turn,
/// and take the place of no later one.
pub fn outdated(points: &[Point]) -> Vec<Uuid> {
    let newest = |period: fn(u64) -> u64, count: usize| {
        let (mut periods, mut kept) = (Vec::new(), Vec::new());
        for (id, created_at) in daily(points).rev() {
            let period = period(created_at);
            if periods.len() < count && !periods.contains(&period) {
                periods.push(period);
                kept.push(id);
            }
        }
        kept
    };
    let (days, weeks) = (newest(day, DAILY), newest(week, WEEKLY));
    let gone = daily(points).filter(|(id, _)| !days.contains(id) && !weeks.contains(id));
    gone.map(|(id, _)| id).collect()
}

/// The daily points that are not young, the oldest first. A point is as old as the ones after it,
/// whatever its own date says.
pub fn settled(points: &[Point], now: u64) -> Vec<(Uuid, u64)> {
    let old = |point: &Point| {
        let made = point.created_at;
        made.is_some_and(|made| now.saturating_sub(made) >= YOUNG)
    };
    let last_old = points.iter().rposition(old);
    daily(&points[..last_old.map_or(0, |last| last + 1)]).collect()
}

/// The daily points that may go when space is low. The newest point of the folder stays, whoever
/// made it.
pub fn removable(points: &[Point], now: u64) -> Vec<(Uuid, u64)> {
    let newest = newest(points).map(|point| point.id);
    let mut settled = settled(points, now);
    settled.retain(|(id, _)| Some(*id) != newest);
    settled
}

/// The points of copies. No person sees them, so one that stays by mistake would hold space unseen.
pub fn of_copies(points: &[Point]) -> impl Iterator<Item = Uuid> {
    let copies = points.iter();
    let copies = copies.filter(|point| point.kind == PointKind::Temporary);
    copies.map(|point| point.id)
}

/// The newest point that a person can restore from.
pub fn newest(points: &[Point]) -> Option<&Point> {
    let mut latest = points.iter().rev();
    latest.find(|point| point.kind != PointKind::Temporary)
}

/// Whether a backup reads the folder now. After a day its point only waits to go.
pub fn is_copied(points: &[Point], now: u64) -> bool {
    let mut copies = points
        .iter()
        .filter(|point| point.kind == PointKind::Temporary);
    copies.any(|point| {
        point
            .created_at
            .is_some_and(|made| now.abs_diff(made) < DAY)
    })
}

pub fn daily(points: &[Point]) -> impl DoubleEndedIterator<Item = (Uuid, u64)> {
    let daily = points.iter().filter(|point| point.kind == PointKind::Daily);
    daily.filter_map(|point| Some((point.id, point.created_at?)))
}

#[cfg(test)]
mod tests;
