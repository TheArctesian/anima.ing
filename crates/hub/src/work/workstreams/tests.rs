//! The pure rules of a workstream: the levels, the state of a piece and the merge.

mod definition;
mod lead;
mod merging;
mod pieces;

use super::Level;

#[test]
fn wks_018_only_full_auto_starts_work_that_nobody_accepted_and_merges() {
    let starts = |level: Level| [level.lead_starts(false), level.lead_starts(true)];
    assert_eq!(starts(Level::Propose), [false, false]);
    assert_eq!(starts(Level::Work), [false, true]);
    assert_eq!(starts(Level::FullAuto), [true, true]);
    assert!(Level::FullAuto.hub_merges());
    assert!(!Level::Propose.hub_merges() && !Level::Work.hub_merges());
}
