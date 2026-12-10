//! The page of one read (K8 Section 13.2), on lists of any length.

use daemon_core::wire::MOST_SESSION_ENTRIES;

use super::super::reads::page;

#[test]
fn k8_13_2_a_page_holds_at_most_64_entries_after_the_sequence_asked() {
    let items: Vec<(i64, u32)> = (1..=200_u32).map(|n| (i64::from(n) * 2 - 1, n)).collect();
    let (newest_page, more) = page(items.clone(), None);
    assert_eq!(newest_page.len(), MOST_SESSION_ENTRIES);
    assert_eq!(newest_page.last().map(|item| item.1), Some(200));
    assert!(!more);
    let (first, more) = page(items.clone(), Some(0));
    assert_eq!(first.len(), MOST_SESSION_ENTRIES);
    assert_eq!(first[0], (1, 1));
    assert!(more);
    let (after, _) = page(items.clone(), Some(2));
    assert_eq!(
        after[0],
        (3, 2),
        "a sequence that is not in the list still pages"
    );
    let (end, more) = page(items, Some(399));
    assert_eq!(end, []);
    assert!(!more);
}

#[test]
fn k8_13_2_a_page_is_valid_for_every_after_property() {
    // A small property test: for each `after` and each length, the page is increasing, past
    // `after`, at most 64, and `more` says whether an item was left out after it.
    for length in [0_usize, 1, 63, 64, 65, 130] {
        let items: Vec<(i64, ())> = (0..length)
            .map(|n| (i64::try_from(n).unwrap() * 3 + 1, ()))
            .collect();
        for after in [None, Some(0), Some(1), Some(2), Some(100), Some(1_000)] {
            let (given, more) = page(items.clone(), after);
            assert!(given.len() <= MOST_SESSION_ENTRIES);
            assert!(given.windows(2).all(|pair| pair[0].0 < pair[1].0));
            let floor = after.unwrap_or(0);
            assert!(given.iter().all(|(sequence, ())| *sequence > floor));
            let last = given.last().map_or(floor, |item| item.0);
            let left = items.iter().any(|(sequence, ())| *sequence > last);
            assert_eq!(more, after.is_some() && left);
        }
    }
}
