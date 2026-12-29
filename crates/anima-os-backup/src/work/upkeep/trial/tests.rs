use super::*;

use super::super::share::GIB;

const DAY: i64 = 24 * 3600;

fn copy(thing: &str, (at, bytes): (i64, u64), complete: bool) -> StoredCopy {
    let mut tags = vec![thing.to_owned()];
    tags.extend(complete.then(|| "complete".to_owned()));
    StoredCopy {
        copy: format!("{at:064x}").parse().unwrap(),
        at: chrono::DateTime::from_timestamp(at, 0).unwrap().into(),
        tags,
        paths: Vec::new(),
        files: None,
        bytes: Some(bytes),
    }
}

fn last(thing: &str, at: i64) -> TestedThing {
    TestedThing {
        thing: thing.parse().unwrap(),
        result: HowTested::Whole,
        at: Some(at),
        files: 3,
        bytes: 9,
    }
}

#[test]
fn the_longest_untested_thing_is_first() {
    let copies = [
        copy("app:a", (1, 10), true),
        copy("app:b", (2, 90), true),
        copy("app:c", (3, 70), true),
        copy("app:d", (4, 5), false),
        copy("app:a", (5, 10), true),
        copy("app:a", (6, 10), false),
    ];
    let before = [last("app:a", 300), last("app:d", 200)];
    let turns = turns(&copies, &before);
    let order: Vec<_> = turns.iter().map(|turn| turn.thing.to_string()).collect();
    assert_eq!(order, ["app:c", "app:b", "app:d", "app:a"]);
    assert_eq!(turns[3].copy.unwrap().at.timestamp(), 5, "the complete one");
    assert!(turns[2].copy.is_none());
}

#[test]
fn an_earlier_result_counts_for_a_month_and_a_half() {
    let after = |days: i64| {
        let turn = Turn {
            thing: "app:a".parse().unwrap(),
            copy: None,
            last: Some(last("app:a", 0)),
        };
        result(turn, None, days * DAY)
    };
    assert_eq!(after(45), last("app:a", 0));
    let late = after(46);
    assert_eq!((late.result, late.at), (HowTested::NotTested, Some(0)));
}

/// Things of `size` bytes in files of `file` bytes.
type Sizes = Vec<(u64, u64)>;

/// What a test takes from a thing, as `Trial::come_back` does.
fn takes(limits: Limits, (size, file): (u64, u64)) -> Option<(HowTested, Restored)> {
    let back = |how, bytes| Some((how, Restored { files: 1, bytes }));
    if size <= limits.most {
        back(HowTested::Whole, size)
    } else if limits.enough > 0 && file <= limits.most - limits.enough {
        let bytes = limits.enough.div_ceil(file) * file;
        back(HowTested::Sample, bytes.min(limits.most))
    } else {
        None
    }
}

/// Tests each month, and gives for each thing the longest time without a test, in months. What the
/// answer says of each thing is always true.
fn waits(sizes: &Sizes, room: u64) -> Vec<i64> {
    let name = |index: usize| format!("app:a{index}");
    let copies: Vec<_> = sizes
        .iter()
        .enumerate()
        .map(|(index, (size, _))| {
            let at = i64::try_from(index).unwrap();
            copy(&name(index), (at, *size), true)
        })
        .collect();
    let mut before = Vec::new();
    let mut wait = vec![0; sizes.len()];
    let mut tested = vec![0; sizes.len()];
    for month in 1..=36 {
        let now = month * MONTH;
        let turns = turns(&copies, &before);
        let mut shares = Shares::new(turns.iter().map(|turn| turn.copy.unwrap().bytes));
        let mut all = 0;
        let mut things = Vec::new();
        for turn in turns {
            let index = usize::try_from(turn.copy.unwrap().at.timestamp()).unwrap();
            let limits = shares.next(room);
            assert!(limits.most <= room);
            let back = takes(limits, sizes[index]);
            if let Some((_, back)) = back {
                shares.took(back.bytes);
                all += back.bytes;
                tested[index] = month;
            }
            wait[index] = wait[index].max(month - tested[index]);
            let said = result(turn, back, now);
            let recent = tested[index] > 0 && now - tested[index] * MONTH <= DUE;
            assert_eq!(said.result != HowTested::NotTested, recent);
            things.push(said);
        }
        assert!(all <= 50 * GIB, "{all} bytes in one test");
        before = things;
    }
    wait
}

#[test]
fn each_of_many_things_is_tested_every_month() {
    const MIB: u64 = 1024 * 1024;
    for count in [1, 11, 14, 60, 200] {
        let mixed: Sizes = (0..count)
            .map(|index| match index % 4 {
                0 => (MIB, MIB),
                1 => (3 * GIB, 4 * MIB),
                2 => (20 * GIB, 20 * MIB),
                _ => (2000 * GIB, 50 * MIB),
            })
            .collect();
        let large = vec![(900 * GIB, 30 * MIB); count];
        for (things, room) in [(mixed, 90), (large.clone(), 90), (large, 2)] {
            assert_eq!(waits(&things, room * GIB), vec![0; count], "{room} GiB");
        }
    }
}

#[test]
fn things_with_very_large_files_take_turns_among_many() {
    for count in [1, 11, 14, 60, 200] {
        let mut things: Sizes = vec![(900 * GIB, 1024 * 1024); count];
        things.extend([(900 * GIB, 12 * GIB); 3]);
        // One file is larger than any test. That must not keep the turn of the others.
        things.push((900 * GIB, 60 * GIB));
        let all = waits(&things, 90 * GIB);
        assert_eq!(all[..count], vec![0; count]);
        assert!(
            all[count..count + 3].iter().all(|wait| *wait <= 3),
            "{all:?}"
        );
        assert_eq!(all[count + 3], 36, "it is said to be not tested");
    }
}
