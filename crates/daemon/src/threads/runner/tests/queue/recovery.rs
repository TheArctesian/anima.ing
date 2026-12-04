//! Queue recovery after a daemon restart or holder exit.

use super::{DONE, NONE, Refusal, Thread, Uuid, held_claude, line, prompts, queue};

#[test]
fn thr_196_restart_pauses_the_saved_queue_and_stop_keeps_it() {
    let mut thread = held_claude();
    queue(&mut thread, 1, "first");
    queue(&mut thread, 2, "second");
    let saved = serde_json::to_string(&thread.saved()).expect("record");
    let mut restored = Thread::restore(serde_json::from_str(&saved).expect("saved queue"), None);
    assert_eq!(
        restored
            .row
            .queued
            .iter()
            .map(|queued| queued.text.as_str())
            .collect::<Vec<_>>(),
        ["first", "second"]
    );
    assert_eq!(prompts(&line(&mut restored, DONE)), NONE);
    restored.exited(Some(0), None);
    assert_eq!(restored.row.queued.len(), 2);
    assert_eq!(
        restored.queue(Uuid::from_u128(3), "late".to_owned()),
        Err(Refusal::NotRunning)
    );
}

#[test]
fn thr_196_restart_keeps_a_prompt_that_may_have_reached_the_holder() {
    let mut thread = held_claude();
    queue(&mut thread, 1, "uncertain");
    queue(&mut thread, 2, "waiting");
    assert_eq!(prompts(&line(&mut thread, DONE)), ["uncertain"]);
    let saved = serde_json::to_string(&thread.saved()).expect("record before the holder reply");
    let mut restored = Thread::restore(serde_json::from_str(&saved).expect("saved queue"), None);
    assert_eq!(
        restored
            .row
            .queued
            .iter()
            .map(|queued| queued.text.as_str())
            .collect::<Vec<_>>(),
        ["uncertain", "waiting"]
    );
    assert!(restored.row.queued[0].maybe_sent);
    assert!(!restored.row.queued[1].maybe_sent);
    assert_eq!(prompts(&line(&mut restored, DONE)), NONE);
    restored
        .send(&agent_threads::drive::Prompt::plain("another turn"), true)
        .expect("send");
    assert_eq!(prompts(&line(&mut restored, DONE)), NONE);
    let (text, _) = restored
        .take_queued(Uuid::from_u128(1))
        .expect("explicit retry");
    assert_eq!(text, "uncertain");
}

#[test]
fn thr_196_holder_exit_recovers_the_in_flight_prompt_without_sending_again() {
    let mut thread = held_claude();
    queue(&mut thread, 1, "uncertain");
    queue(&mut thread, 2, "waiting");
    assert_eq!(prompts(&line(&mut thread, DONE)), ["uncertain"]);
    thread.exited(Some(0), None);
    assert_eq!(thread.row.queued.len(), 2);
    assert_eq!(thread.row.queued[0].id, Uuid::from_u128(1));
    assert!(thread.row.queued[0].maybe_sent);
    assert!(!thread.row.queued[1].maybe_sent);
    assert_eq!(prompts(&thread.next_queued()), NONE);
}
