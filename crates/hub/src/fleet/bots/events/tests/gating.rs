//! The gate of "Who may ask" and of the state of a bot (THR-265, THR-268, THR-279), and the
//! audit entry of a trigger (THR-280).

use uuid::Uuid;

use super::{ASKER, STRANGER, all_kinds, confirmed, event};
use crate::fleet::bots::{
    events::gate::{PENDING_MOST, Verdict, verdict},
    model::{Place, Reason, TriggerKind, TriggerOutcome},
    trail,
};

#[test]
fn thr_268_an_account_not_on_the_list_starts_no_run() {
    let bot = confirmed(all_kinds(), Place::Hub);
    assert_eq!(
        verdict(&bot, &event(Some(STRANGER), Some("mallory")), 0),
        Verdict::Refused(Reason::NotOnList)
    );
    assert_eq!(
        verdict(&bot, &event(None, None), 0),
        Verdict::Refused(Reason::NotOnList)
    );
}

#[test]
fn thr_268_a_login_that_copies_an_account_on_the_list_starts_no_run() {
    let bot = confirmed(all_kinds(), Place::Hub);
    let spoof = event(Some(STRANGER), Some("octo"));
    assert_eq!(
        verdict(&bot, &spoof, 0),
        Verdict::Refused(Reason::NotOnList)
    );
    let renamed = event(Some(ASKER), Some("someone-else"));
    assert_eq!(
        verdict(&bot, &renamed, 0),
        Verdict::Waits(Reason::HubSignInMissing)
    );
}

#[test]
fn thr_279_a_paused_bot_skips_an_event_of_an_account_on_the_list() {
    let mut bot = all_kinds();
    bot.paused = true;
    assert_eq!(
        verdict(&bot, &event(Some(ASKER), None), 0),
        Verdict::Skipped(Reason::Paused)
    );
    assert_eq!(
        verdict(&bot, &event(Some(STRANGER), None), 0),
        Verdict::Refused(Reason::NotOnList)
    );
    assert_eq!(
        Verdict::Skipped(Reason::Paused).trigger(),
        (TriggerOutcome::Skipped, Reason::Paused)
    );
}

#[test]
fn thr_265_a_bot_keeps_at_most_20_pending_events() {
    let bot = all_kinds();
    let asked = event(Some(ASKER), None);
    assert_eq!(
        verdict(&bot, &asked, PENDING_MOST - 1),
        Verdict::Waits(Reason::TermsNotConfirmed)
    );
    assert_eq!(
        verdict(&bot, &asked, PENDING_MOST),
        Verdict::Refused(Reason::PendingFull)
    );
}

#[test]
fn thr_265_an_event_that_passes_waits_with_the_reason_that_k1_has() {
    let asked = event(Some(ASKER), None);
    let unconfirmed = all_kinds();
    assert_eq!(
        verdict(&unconfirmed, &asked, 0).trigger(),
        (TriggerOutcome::Waiting, Reason::TermsNotConfirmed)
    );
    let mut hub = confirmed(all_kinds(), Place::Hub);
    assert_eq!(
        verdict(&hub, &asked, 0).trigger(),
        (TriggerOutcome::Waiting, Reason::HubSignInMissing)
    );
    hub.hub_sign_in = true;
    assert_eq!(
        verdict(&hub, &asked, 0).trigger(),
        (TriggerOutcome::Waiting, Reason::RunnerNotReady)
    );
}

#[test]
fn thr_265_a_node_bot_with_confirmed_terms_waits_for_its_runner() {
    let asked = event(Some(ASKER), None);
    let node = Place::Node {
        device: Uuid::now_v7().into(),
        folder: "/srv/repo".to_owned(),
    };
    let on_node = confirmed(all_kinds(), node);
    assert_eq!(
        verdict(&on_node, &asked, 0),
        Verdict::Waits(Reason::RunnerNotReady)
    );
    assert_eq!(
        verdict(&on_node, &asked, 0).trigger(),
        (TriggerOutcome::Waiting, Reason::RunnerNotReady)
    );
    let entry = trail::triggered(
        &on_node,
        &asked,
        Uuid::now_v7().into(),
        verdict(&on_node, &asked, 0),
    );
    assert_eq!(entry.change["reason"], "runner_not_ready");
}

#[test]
fn thr_268_only_a_refused_failed_run_names_the_account_that_caused_it() {
    assert!(TriggerKind::FailedWorkflowRun.names_author(TriggerOutcome::Refused));
    for outcome in [
        TriggerOutcome::Started,
        TriggerOutcome::Waiting,
        TriggerOutcome::Skipped,
    ] {
        assert!(!TriggerKind::FailedWorkflowRun.names_author(outcome));
    }
    for kind in [TriggerKind::Mention, TriggerKind::Label] {
        assert!(kind.names_author(TriggerOutcome::Waiting));
        assert!(kind.names_author(TriggerOutcome::Refused));
    }
    for kind in [TriggerKind::Schedule, TriggerKind::Manual] {
        assert!(!kind.names_author(TriggerOutcome::Refused));
    }
}

#[test]
fn thr_280_the_trigger_entry_holds_digits_and_no_login_or_text() {
    let bot = all_kinds();
    let asked = event(Some(ASKER), Some("octo-login-marker"));
    let decided = verdict(&bot, &asked, 0);
    let entry = trail::triggered(&bot, &asked, Uuid::now_v7().into(), decided);
    let all = format!("{} {}", entry.message, entry.change);
    assert!(!all.contains("octo-login-marker"), "{all}");
    assert!(!all.contains("INSTRUCTIONS-MARKER"), "{all}");
    assert_eq!(entry.change["author"], "501");
    assert_eq!(entry.change["reference"], "issue#3");
    assert_eq!(entry.change["outcome"], "waiting");
    assert_eq!(entry.change["reason"], "terms_not_confirmed");
    assert_eq!(entry.change["action"], "bot.trigger");
}
