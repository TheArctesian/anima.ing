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

#[test]
fn thr_196_a_buffered_claude_receipt_reconciles_after_exit() {
    for edited in [false, true] {
        let (mut thread, queued, replay) = prepared_claude();
        thread.exited(Some(0), None);
        if edited {
            thread
                .requeue(queued, "edited".into())
                .expect("change waiting input");
        }
        line(&mut thread, &replay);
        assert_eq!(thread.row.queued.len(), usize::from(edited));
        if edited {
            assert_eq!(thread.row.queued[0].text, "edited");
        }
    }
}

#[test]
fn th64_a_receipt_cannot_resolve_an_edited_dispatch_or_a_different_child() {
    for (pid, edited) in [(32, false), (31, true)] {
        let (thread, queued, replay) = prepared_claude();
        let mut restored = Thread::restore(thread.saved(), None);
        restored.receipt_process(Some(pid));
        if edited {
            restored.requeue(queued, "edited".into()).expect("edit");
        }
        line(&mut restored, &replay);
        assert_eq!(restored.row.queued.len(), 1);
        assert!(restored.row.queued[0].maybe_sent);
        assert_eq!(
            restored.row.queued[0].text,
            if edited { "edited" } else { "uncertain" }
        );
    }
}

fn prepared_claude() -> (Thread, Uuid, String) {
    let mut thread = held_claude();
    line(
        &mut thread,
        r#"{"type":"system","subtype":"init","session_id":"queue","model":"made"}"#,
    );
    thread.receipt_process(Some(31));
    queue(&mut thread, 1, "uncertain");
    let steps = line(&mut thread, DONE);
    let queued = Uuid::from_u128(1);
    let wire = steps
        .iter()
        .find_map(|step| match step {
            super::Step::Write(line) => Some(line),
            _ => None,
        })
        .expect("prepared write");
    let value: serde_json::Value = serde_json::from_str(wire).expect("outgoing input");
    assert!(
        value["uuid"].is_string(),
        "the queued input carries its receipt"
    );
    let replay = serde_json::json!({
        "type": "user", "isReplay": true, "uuid": value["uuid"], "session_id": "queue",
    });
    (thread, queued, replay.to_string())
}

#[test]
fn thr_196_a_provider_rejection_restores_the_prompt_to_the_paused_queue() {
    let (mut thread, _) = super::codex_in_a_turn(&mut super::counter());
    let queued = Uuid::from_u128(1);
    queue(&mut thread, 1, "follow up");
    let (prompt, _) = thread.take_queued(queued).expect("reserve a queued steer");
    let mut writes = thread
        .send(&agent_threads::drive::Prompt::plain(&prompt), true)
        .expect("steer");
    let write = &mut writes[0];
    thread.expect_queue_receipt(queued, write);
    let request: serde_json::Value = serde_json::from_str(write).expect("provider request");
    let rejection =
        serde_json::json!({"id":request["id"], "error":{"code":-32602,"message":"rejected"}});
    line(&mut thread, &rejection.to_string());
    assert_eq!(thread.row.queued[0].text, "follow up");
    assert!(thread.row.queue_paused);
    assert!(!thread.row.queued[0].maybe_sent);
}

#[test]
fn thr_196_an_existing_claude_without_replay_keeps_accepted_input_visible() {
    let mut old = held_claude().saved();
    old.claude_queue_replay = false;
    let mut thread = Thread::restore(old, None);
    queue(&mut thread, 1, "older session");
    let queued = Uuid::from_u128(1);
    let (text, _) = thread
        .take_queued(queued)
        .expect("reserve an explicit send");
    let shown = crate::threads::runner::thread::Shown {
        text,
        ..Default::default()
    };
    thread.sent_to(&shown, Some(queued));
    assert_eq!(thread.row.queued[0].text, "older session");
    assert!(thread.row.queued[0].maybe_sent);
    assert!(thread.row.queue_paused);
}
