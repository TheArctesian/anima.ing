//! The verdict on a time of the schedule (THR-264 to THR-266, THR-279, THR-280; OD-THR133), the
//! next times that K1 shows, and the audit entry of a time.

use chrono::TimeDelta;
use uuid::Uuid;

use super::{INSTRUCTIONS, NONE, READY, bot, every, node_bot, utc};
use crate::fleet::bots::{
    events::Verdict,
    model::{Place, Reason},
    schedule::{gate::verdict, node::Node, planned},
    trail,
};

#[test]
fn thr_277_planned_shows_five_times_and_none_while_paused() {
    let mut bot = bot(Place::Hub, every(1, "UTC"));
    let now = utc("2026-12-08T12:10:00Z");
    let times = planned(&bot, now);
    assert_eq!(times.len(), 5);
    assert_eq!(times[0], utc("2026-12-08T13:00:00Z"));
    assert!(
        times
            .windows(2)
            .all(|pair| pair[1] - pair[0] == TimeDelta::hours(1))
    );
    bot.paused = true;
    assert_eq!(planned(&bot, now), NONE);
    bot.paused = false;
    bot.definition.schedule = None;
    assert_eq!(planned(&bot, now), NONE);
}

#[test]
fn thr_279_a_paused_bot_skips_its_time() {
    let mut bot = bot(Place::Hub, every(1, "UTC"));
    bot.paused = true;
    bot.active_run = Some(Uuid::now_v7());
    assert_eq!(verdict(&bot, None, true), Verdict::Skipped(Reason::Paused));
}

#[test]
fn thr_266_an_active_run_makes_the_time_a_skip() {
    let mut bot = bot(Place::Hub, every(1, "UTC"));
    bot.active_run = Some(Uuid::now_v7());
    assert_eq!(
        verdict(&bot, None, true),
        Verdict::Skipped(Reason::ActiveRun)
    );
}

#[test]
fn thr_265_the_schedule_keeps_one_pending_time() {
    let bot = bot(Place::Hub, every(1, "UTC"));
    assert_eq!(
        verdict(&bot, None, false),
        Verdict::Waits(Reason::RunnerNotReady)
    );
    assert_eq!(
        verdict(&bot, None, true),
        Verdict::Refused(Reason::PendingFull)
    );
}

#[test]
fn thr_264_a_switch_of_the_node_that_is_off_refuses_the_time() {
    let bot = node_bot();
    let work_off = Node {
        takes_work: Some(false),
        ..READY
    };
    assert_eq!(
        verdict(&bot, Some(work_off), false),
        Verdict::Refused(Reason::WorkOff)
    );
    let threads_off = Node {
        threads_here: Some(false),
        ..READY
    };
    assert_eq!(
        verdict(&bot, Some(threads_off), false),
        Verdict::Refused(Reason::ThreadsOff)
    );
    let never_claimed = Node {
        up: true,
        takes_work: None,
        threads_here: None,
    };
    assert_eq!(
        verdict(&bot, Some(never_claimed), false),
        Verdict::Refused(Reason::WorkOff),
        "a switch that the hub never heard counts as off"
    );
}

#[test]
fn thr_265_a_time_of_a_node_that_is_down_waits_for_it() {
    let bot = node_bot();
    let down = Node { up: false, ..READY };
    assert_eq!(
        verdict(&bot, Some(down), false),
        Verdict::Waits(Reason::NodeDown)
    );
    assert_eq!(
        verdict(&bot, Some(READY), false),
        Verdict::Waits(Reason::RunnerNotReady)
    );
}

#[test]
fn a_time_waits_in_the_order_of_the_events() {
    let mut bot = node_bot();
    bot.terms = None;
    let down = Node { up: false, ..READY };
    assert_eq!(
        verdict(&bot, Some(down), false),
        Verdict::Waits(Reason::TermsNotConfirmed)
    );
    let mut on_hub = super::bot(Place::Hub, every(1, "UTC"));
    on_hub.hub_sign_in = false;
    assert_eq!(
        verdict(&on_hub, None, false),
        Verdict::Waits(Reason::HubSignInMissing)
    );
}

#[test]
fn thr_280_the_entry_of_a_time_holds_no_instructions() {
    let bot = bot(Place::Hub, every(1, "UTC"));
    let entry = trail::scheduled(
        &bot,
        "2026-12-08T12:00:00Z",
        Verdict::Waits(Reason::RunnerNotReady).trigger(),
    );
    let text = format!("{} {}", entry.message, entry.change);
    assert!(!text.contains(INSTRUCTIONS), "{text}");
    assert_eq!(entry.change["action"], "bot.trigger");
    assert_eq!(entry.change["kind"], "schedule");
    assert_eq!(entry.change["outcome"], "waiting");
    assert_eq!(entry.change["reason"], "runner_not_ready");
    assert!(entry.change["author"].is_null());
}
