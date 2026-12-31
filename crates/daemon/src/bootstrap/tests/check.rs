//! The check of the new daemon (ROL-029, ROL-030), with the time as a parameter (CQ-021).

use proptest::prelude::*;

use crate::bootstrap::check::{CHECK_MS, Check, Failure, Observation, Verdict};
use crate::bootstrap::tests::version;
use crate::update::trial::Mark;

const NOW: &str = "0123456789abcdef0123456789abcdef";
const BEFORE: &str = "fedcba9876543210fedcba9876543210";

/// The mark in `text` as the bootstrap reads it from the file: `None` unless it is one mark.
fn mark(text: &str) -> Option<Mark> {
    Mark::parse(text.as_bytes())
}

fn seen<'a>(state: &'a str, restarts: u32, mark: Option<&'a Mark>) -> Observation<'a> {
    Observation {
        state,
        invocation: NOW,
        restarts,
        mark,
    }
}

#[test]
fn u28_rol_029_the_mark_of_this_start_and_version_passes_the_check() {
    let mut check = Check::new(version("0.9.0"), 1_000);
    let good = mark(&format!("0.9.0 {NOW}\n"));
    assert_eq!(
        check.observe(1_000, seen("active", 0, None)),
        Verdict::Waiting
    );
    assert_eq!(
        check.observe(5_000, seen("active", 0, good.as_ref())),
        Verdict::Passed
    );
}

#[test]
fn u28_rol_029_a_mark_of_an_earlier_start_or_of_another_version_does_not_pass() {
    let mut check = Check::new(version("0.9.0"), 0);
    for text in [
        format!("0.9.0 {BEFORE}\n"),
        format!("0.8.9 {NOW}\n"),
        format!("0.9.0 {NOW}"),
        format!("0.9.0  {NOW}\n"),
    ] {
        assert_eq!(
            check.observe(1, seen("active", 0, mark(&text).as_ref())),
            Verdict::Waiting,
            "{text:?}"
        );
    }
    // A mark while the unit waits to start again does not pass either.
    let good = mark(&format!("0.9.0 {NOW}\n"));
    assert_eq!(
        check.observe(2, seen("activating", 0, good.as_ref())),
        Verdict::Waiting
    );
}

#[test]
fn u28_rol_030_three_failed_starts_counted_from_the_first_look_fail_the_check() {
    let mut check = Check::new(version("0.9.0"), 0);
    assert_eq!(
        check.observe(0, seen("activating", 4, None)),
        Verdict::Waiting
    );
    assert_eq!(
        check.observe(10, seen("activating", 6, None)),
        Verdict::Waiting
    );
    assert_eq!(
        check.observe(20, seen("active", 7, None)),
        Verdict::Failed(Failure::StartFailed)
    );
}

#[test]
fn u28_rol_030_a_stopped_unit_fails_and_three_minutes_with_no_mark_fail() {
    let mut check = Check::new(version("0.9.0"), 100);
    assert_eq!(
        check.observe(200, seen("failed", 0, None)),
        Verdict::Failed(Failure::Stopped)
    );
    let mut check = Check::new(version("0.9.0"), 100);
    assert_eq!(
        check.observe(100 + CHECK_MS - 1, seen("active", 0, None)),
        Verdict::Waiting
    );
    assert_eq!(
        check.observe(100 + CHECK_MS, seen("active", 0, None)),
        Verdict::Failed(Failure::NoCheck)
    );
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(4000))]

    /// A mark that the daemon's account writes is hostile: any text reads without a panic, and only
    /// one exact form gives a mark, read as the second unit reads it.
    #[test]
    fn u28_any_mark_text_reads_without_a_panic(text in "\\PC{0,80}\n?") {
        if let Some(read) = mark(&text) {
            prop_assert_eq!(read.text(), text);
        }
    }

    #[test]
    fn u28_no_time_and_no_state_passes_without_the_mark(
        now in 0..2 * CHECK_MS,
        restarts in 0u32..10,
        state in prop::sample::select(vec![
            "active", "activating", "deactivating", "reloading", "inactive", "failed", "",
        ]),
    ) {
        let mut check = Check::new(version("0.9.0"), 0);
        prop_assert_ne!(check.observe(now, seen(state, restarts, None)), Verdict::Passed);
    }
}
