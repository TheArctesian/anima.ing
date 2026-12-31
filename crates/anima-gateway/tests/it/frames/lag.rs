//! The client's lag from its answers to `sync`, as guacd computes it (RA-067).

use std::time::Duration;

use anima_gateway::frames::{Lag, Pace, Pacing, lag};

const PACE: Pace = Pace {
    least_interval: Duration::ZERO,
    most_unanswered: 8,
    most_on_long_path: 8,
};

const fn at(millis: u64) -> Duration {
    Duration::from_millis(millis)
}

fn ms(lag: Option<Lag>) -> Option<(u128, u128)> {
    lag.map(|lag| (lag.round_trip.as_millis(), lag.processing.as_millis()))
}

/// Sends a frame at `sent` and answers it at `answered`.
fn frame(pacing: &mut Pacing, sent: u64, answered: u64) {
    let timestamp = pacing.send(at(sent)).expect("a frame may go");
    pacing.answered(&timestamp.to_string(), at(answered));
}

#[test]
fn no_lag_is_known_before_the_first_answer() {
    let mut pacing = Pacing::new(PACE);
    pacing.send(at(10)).expect("a frame may go");
    assert_eq!(pacing.lag(), None);
}

#[test]
fn the_first_answer_is_all_round_trip() {
    let mut pacing = Pacing::new(PACE);
    frame(&mut pacing, 100, 140);
    assert_eq!(ms(pacing.lag()), Some((40, 0)));
}

#[test]
fn a_slower_answer_counts_as_processing_lag_over_the_round_trip_before() {
    let mut pacing = Pacing::new(PACE);
    frame(&mut pacing, 100, 140);
    frame(&mut pacing, 200, 290);
    assert_eq!(ms(pacing.lag()), Some((40, 50)));
}

#[test]
fn a_faster_answer_lowers_the_round_trip() {
    let mut pacing = Pacing::new(PACE);
    frame(&mut pacing, 100, 140);
    frame(&mut pacing, 200, 225);
    assert_eq!(ms(pacing.lag()), Some((25, 0)));
}

#[test]
fn an_answer_older_than_the_newest_changes_nothing() {
    let mut pacing = Pacing::new(PACE);
    let first = pacing.send(at(100)).expect("a frame may go");
    let second = pacing.send(at(200)).expect("a frame may go");
    pacing.answered(&second.to_string(), at(230));
    pacing.answered(&first.to_string(), at(900));
    assert_eq!(ms(pacing.lag()), Some((30, 0)));
}

#[test]
fn an_answer_for_a_frame_not_sent_is_refused() {
    let mut pacing = Pacing::new(PACE);
    let sent = pacing.send(at(100)).expect("a frame may go");
    pacing.answered(&(sent + 1).to_string(), at(140));
    assert_eq!(pacing.lag(), None);
}

#[test]
fn the_lag_is_reported_once_each_second_after_a_new_answer() {
    let mut pacing = Pacing::new(PACE);
    assert_eq!(pacing.report(at(0)), None, "nothing to report yet");
    frame(&mut pacing, 0, 30);
    assert!(pacing.report(at(30)).is_some());
    frame(&mut pacing, 100, 130);
    assert_eq!(
        pacing.report(at(500)),
        None,
        "within a second of the last report"
    );
    assert!(pacing.report(at(1030)).is_some());
    assert_eq!(
        pacing.report(at(5000)),
        None,
        "no answer since the last report"
    );
}

#[test]
fn the_report_is_the_lag_instruction_in_whole_milliseconds() {
    let report = lag(Lag {
        round_trip: Duration::from_micros(41_900),
        processing: Duration::from_millis(7),
    });
    assert_eq!(report.opcode, "lag");
    assert_eq!(report.args, ["41", "7"]);
}
