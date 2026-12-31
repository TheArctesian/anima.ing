//! The parsers of hostile input: any text goes in, no panic comes out (THR-263, THR-268, THR-280).

use proptest::prelude::*;
use uuid::Uuid;

use super::draft;
use crate::fleet::bots::{
    askers,
    definition::{self, Draft, DraftSchedule},
    model::Weekday,
};

#[test]
fn askers_are_digits_from_1_to_2_pow_53_at_most_100() {
    let list = |ids: &[&str]| ids.iter().map(|id| (*id).to_owned()).collect::<Vec<_>>();
    assert_eq!(askers::parse(&list(&["42", "7", "42"])), Ok(vec![7, 42]));
    assert_eq!(
        askers::parse(&list(&["9007199254740992"])),
        Ok(vec![1 << 53])
    );
    for bad in [
        "0",
        "-1",
        "+1",
        "1e3",
        "",
        "octocat",
        "9007199254740993",
        "12345678901234567",
    ] {
        assert!(askers::parse(&list(&[bad])).is_err(), "{bad}");
    }
    let many: Vec<String> = (1..=101).map(|id: i32| id.to_string()).collect();
    assert!(askers::parse(&many).is_err());
    assert!(askers::parse(&many[..100]).is_ok());
}

#[test]
fn the_difference_names_added_and_removed_accounts() {
    assert_eq!(
        askers::difference(&[1, 2, 3], &[2, 3, 4]),
        (vec![4], vec![1])
    );
}

proptest! {
    /// The check takes any text without a panic (THR-280).
    #[test]
    fn the_check_takes_any_text(
        name in ".{0,40}",
        instructions in ".{0,64}",
        folder in ".{0,40}",
        zone in ".{0,24}",
        time in ".{0,8}",
    ) {
        let input = Draft {
            name,
            instructions,
            place: Some((Uuid::now_v7().to_string(), folder)),
            schedule: Some(DraftSchedule {
                time: Some(time),
                days: Some(vec![Weekday::Sunday]),
                every_hours: None,
                time_zone: zone,
            }),
            ..draft()
        };
        let _checked = definition::check(input);
    }

    /// Each accepted account is an ID from 1 to 2^53 and the list is sorted with no repeat.
    #[test]
    fn askers_parse_any_text_safely(ids in proptest::collection::vec("[0-9a-z+-]{0,20}", 0..8)) {
        if let Ok(parsed) = askers::parse(&ids) {
            prop_assert!(parsed.windows(2).all(|pair| pair[0] < pair[1]));
            prop_assert!(parsed.iter().all(|id| (1..=1_i64 << 53).contains(id)));
        }
    }
}
