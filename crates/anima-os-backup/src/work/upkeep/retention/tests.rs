use super::*;

const NOW: &str = "2026-12-29T12:00:00Z";

fn now() -> DateTime<Utc> {
    NOW.parse().unwrap()
}

fn copy(age_days: i64, tags: &[&str]) -> StoredCopy {
    StoredCopy {
        copy: format!("{:064x}", age_days + 1000).parse().unwrap(),
        at: (now() - TimeDelta::days(age_days)).fixed_offset(),
        tags: tags.iter().map(|tag| (*tag).to_owned()).collect(),
        paths: Vec::new(),
        files: None,
        bytes: None,
    }
}

fn removed(copies: &[StoredCopy]) -> Vec<i64> {
    let ids = outdated(copies, now(), Tz::UTC);
    let mut ages: Vec<_> = copies
        .iter()
        .filter(|copy| ids.contains(&copy.copy))
        .map(|copy| (now() - copy.at.to_utc()).num_days())
        .collect();
    ages.sort_unstable();
    ages
}

fn nightly(days: std::ops::Range<i64>) -> Vec<StoredCopy> {
    days.map(|age| copy(age, &["server", "complete"])).collect()
}

#[test]
fn a_year_of_nightly_copies_becomes_a_month_of_days_and_four_months() {
    let copies = nightly(0..365);
    let gone = removed(&copies);
    let kept: Vec<_> = (0..365).filter(|age| !gone.contains(age)).collect();
    // The guard holds December and the end of November already, so four older months remain.
    assert_eq!(kept.len(), 31 + 4, "{kept:?}");
    assert!(kept.iter().take(31).copied().eq(0..31));
}

#[test]
fn nothing_of_the_last_30_days_goes() {
    let mut copies = nightly(0..31);
    copies.push(copy(10, &["server"]));
    copies.push(copy(-400, &["server"]));
    assert_eq!(removed(&copies), Vec::<i64>::new());
}

#[test]
fn old_copies_stay_while_no_newer_ones_exist() {
    assert_eq!(removed(&nightly(200..207)), Vec::<i64>::new());
}

#[test]
fn incomplete_copies_never_push_out_complete_ones() {
    let mut copies = nightly(200..207);
    copies.extend((100..200).map(|age| copy(age, &["server"])));
    // The newest of seven days, of three more weeks and of three more months stay.
    let incomplete_that_go: Vec<_> = (107..200)
        .filter(|age| ![107, 114, 121, 120, 151, 182].contains(age))
        .collect();
    assert_eq!(removed(&copies), incomplete_that_go, "no complete one goes");
    copies.push(copy(50, &["server", "complete"]));
    // The new complete copy takes the place of the oldest of seven days.
    let expected: Vec<_> = (100..200).chain([206]).collect();
    assert_eq!(removed(&copies), expected);
}

#[test]
fn asked_and_kept_copies_stay() {
    let mut copies = nightly(0..200);
    copies.extend((400..405).map(|age| copy(age, &["server", "complete", "asked"])));
    copies.push(copy(900, &["server", "keep"]));
    let gone = removed(&copies);
    assert!(!gone.contains(&900));
    assert_eq!(gone.iter().filter(|age| **age >= 400).count(), 2);
    assert!(gone.contains(&403) && gone.contains(&404), "the oldest go");
}

#[test]
fn each_thing_counts_alone_and_copies_of_others_stay() {
    let mut copies = nightly(0..40);
    copies.push(copy(500, &["folder:a", "complete"]));
    copies.push(copy(600, &["of-a-person"]));
    assert!(removed(&copies).iter().all(|age| *age < 40));
}

#[test]
fn incomplete_copies_count_while_no_complete_one_exists() {
    let copies: Vec<_> = (31..400).map(|age| copy(age, &["folder:a"])).collect();
    let gone = removed(&copies);
    assert_eq!(copies.len() - gone.len(), 7 + 2 + 5, "days, weeks, months");
    assert!(!gone.contains(&31));
}

/// A small generator, so that each run looks at the same histories.
fn next(seed: &mut u64) -> u64 {
    *seed ^= *seed << 13;
    *seed ^= *seed >> 7;
    *seed ^= *seed << 17;
    *seed
}

#[test]
fn a_cleanup_never_takes_the_newest_copies_of_a_thing() {
    let mut seed = 0x9e37_79b9_7f4a_7c15;
    for _ in 0..3000 {
        let count = next(&mut seed) % 60;
        let chance = next(&mut seed) % 5;
        let mut left: Vec<_> = (0..count)
            .map(|_| {
                let age = i64::try_from(next(&mut seed) % 900).unwrap() - 20;
                let thing =
                    ["server", "folder:a", "app:b"][usize::try_from(next(&mut seed) % 3).unwrap()];
                let mut tags = vec![thing];
                tags.extend((next(&mut seed) % 5 < chance).then_some("complete"));
                tags.extend(next(&mut seed).is_multiple_of(9).then_some("asked"));
                let mut made = copy(age, &tags);
                made.copy = format!("{:064x}", next(&mut seed)).parse().unwrap();
                made
            })
            .collect();
        let before = left.clone();
        // Months of cleanups, with no new copy.
        for month in 0..6 {
            let gone = outdated(&left, now() + TimeDelta::days(31 * month), Tz::UTC);
            left.retain(|copy| !gone.contains(&copy.copy));
        }
        for thing in ["server", "folder:a", "app:b"] {
            let of = |copies: &[StoredCopy], complete: bool| {
                let wanted = |copy: &&StoredCopy| {
                    copy.tags[0] == thing && (!complete || has(copy, Mark::Complete))
                };
                copies.iter().filter(wanted).map(|copy| copy.at).max()
            };
            for complete in [false, true] {
                assert_eq!(of(&left, complete), of(&before, complete), "{before:#?}");
            }
            let end = now() + TimeDelta::days(31 * 5);
            let old = left
                .iter()
                .filter(|copy| copy.tags[0] == thing && end.signed_duration_since(copy.at) > GUARD);
            let most = 2 * (7 + 4 + 6 + ASKED);
            assert!(old.count() <= most, "too many stay of {before:#?}");
        }
    }
}
