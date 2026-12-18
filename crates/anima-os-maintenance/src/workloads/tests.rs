use super::{Strategy, parse, strategy};
use proptest::prelude::*;

const ID: &str = "4f1c2a9e8b7d6c5a4f1c2a9e8b7d6c5a4f1c2a9e8b7d6c5a4f1c2a9e8b7d6c5a";

#[test]
fn a_container_that_starts_again_by_itself_is_restarted() {
    assert_eq!(strategy("unless-stopped", ""), Strategy::Restart);
    assert_eq!(strategy("always", "restart"), Strategy::Restart);
}

#[test]
fn a_container_with_no_way_back_holds_the_restart() {
    assert_eq!(strategy("no", ""), Strategy::Hold);
    assert_eq!(strategy("on-failure", ""), Strategy::Hold);
    assert_eq!(strategy("no", "restart"), Strategy::Hold);
}

#[test]
fn the_owner_can_hold_or_keep_a_container_off() {
    assert_eq!(strategy("always", "hold"), Strategy::Hold);
    assert_eq!(strategy("unless-stopped", "off"), Strategy::Off);
    assert_eq!(strategy("no", "off"), Strategy::Off);
    // `always` would start it again after the boot, so "off" cannot be kept.
    assert_eq!(strategy("always", "off"), Strategy::Hold);
    assert_eq!(strategy("always", "later"), Strategy::Hold);
}

#[test]
fn inspect_lines_give_each_container_its_name_and_strategy() {
    let output = format!("{ID}\t/web\tunless-stopped\t\n{ID}\t/batch\tno\toff\n");
    let workloads = parse(&output).expect("parse");
    assert_eq!(workloads.len(), 2);
    assert_eq!(
        (workloads[0].name.as_str(), workloads[0].strategy),
        ("web", Strategy::Restart)
    );
    assert_eq!(
        (workloads[1].name.as_str(), workloads[1].strategy),
        ("batch", Strategy::Off)
    );
    assert_eq!(workloads[0].job(), "container web");
}

#[test]
fn a_line_that_does_not_parse_holds_the_restart() {
    let workloads = parse("garbage\n").expect("parse");
    assert_eq!(workloads[0].strategy, Strategy::Hold);
    assert_eq!(workloads[0].id, "");
}

#[test]
fn a_hostile_name_is_shortened_to_printable_text() {
    let output = format!("{ID}\t/a\u{1b}[31m;rm -rf{}\talways\t\n", "x".repeat(200));
    let workloads = parse(&output).expect("parse");
    assert!(workloads[0].name.len() <= 48);
    assert!(
        workloads[0]
            .name
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"-_.".contains(&b))
    );
}

proptest! {
    #[test]
    fn any_output_parses_or_refuses_without_panic(text in "\\PC{0,600}") {
        if let Ok(workloads) = parse(&text) {
            for workload in workloads {
                prop_assert!(workload.name.len() <= 48);
                prop_assert!(workload.strategy == Strategy::Hold || workload.id.len() == 64);
            }
        }
    }
}
