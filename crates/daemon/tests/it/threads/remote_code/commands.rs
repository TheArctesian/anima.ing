use std::sync::atomic::{AtomicBool, Ordering};

use rustix::process::Signal;
use tokio::sync::Notify;

use super::*;

pub(super) async fn poll(State(hub): State<Hub>) -> Response {
    let gate = {
        let state = hub.0.lock().unwrap();
        k8::command_poll_arrived(&hub, state.done);
        state.poll_gate.clone()
    };
    if let Some(gate) = gate {
        gate.deliver().await;
        k8::command_poll_empty(&hub);
        return StatusCode::NO_CONTENT.into_response();
    }
    tokio::time::sleep(Duration::from_millis(100)).await;
    let mut state = hub.0.lock().unwrap();
    if let Some(stop) = whole_tree::given(&state) {
        return Json(stop).into_response();
    }
    if !state.done || state.delivered == 2 || state.delivered != state.receipts {
        k8::command_poll_empty(&hub);
        return StatusCode::NO_CONTENT.into_response();
    }
    k8::mark(&hub, k8::Phase::FirstEligibleCommandPoll);
    state.delivered += 1;
    Json(json!({"commands":[{
        "id":COMMAND, "account":ACCOUNT, "device":DEVICE, "launch":LAUNCH, "thread":state.runner,
        "payload":{"kind":"prompt", "prompt":"fixture"},
    }]}))
    .into_response()
}

pub(super) async fn receipt(State(hub): State<Hub>, Json(body): Json<Value>) -> StatusCode {
    assert_eq!(body["outcome"], "recorded");
    let mut state = hub.0.lock().unwrap();
    if body["id"] == whole_tree::STOP {
        state.stop = whole_tree::Stop::Recorded;
        return StatusCode::OK;
    }
    assert_eq!(body["id"], COMMAND);
    state.receipts += 1;
    match state.receipts {
        1 => k8::mark(&hub, k8::Phase::FirstCommandReceipt),
        2 => k8::mark(&hub, k8::Phase::SecondCommandReceipt),
        _ => {}
    }
    StatusCode::OK
}

#[derive(Debug, Default)]
pub(super) struct PollGate {
    started: AtomicBool,
    first: Notify,
    release: Notify,
    resumed: Notify,
}

impl PollGate {
    async fn deliver(&self) {
        if self.started.swap(true, Ordering::SeqCst) {
            self.resumed.notify_one();
        } else {
            self.first.notify_one();
            self.release.notified().await;
        }
    }
}

#[tokio::test]
async fn th32_holder_reconnect_keeps_the_existing_command_poll_slot() {
    let gate = Arc::new(PollGate::default());
    let (kit, _home, _folder, hub, serving) =
        fixture::fixture_with_options(None, publication::Replies::Normal, Some(gate.clone()), None)
            .await;
    tokio::time::timeout(Duration::from_secs(60), gate.first.notified())
        .await
        .expect("the first eligible poll should enter the hub");
    wait_for(&hub, |state| ready_claims(state) > 0).await;
    let before = ready_claims(&hub.0.lock().unwrap());
    let original = kit.holder().await;
    original.signal(Signal::TERM);
    tokio::time::timeout(Duration::from_secs(24), async {
        loop {
            if ready_claims(&hub.0.lock().unwrap()) > before {
                return;
            }
            tokio::time::sleep(Duration::from_millis(50)).await;
        }
    })
    .await
    .expect("the daemon should authenticate its replacement holder connection");
    assert!(
        tokio::time::timeout(Duration::from_millis(500), gate.resumed.notified())
            .await
            .is_err(),
        "the new holder connection opened a second concurrent HTTP command poll"
    );
    gate.release.notify_one();
    tokio::time::timeout(Duration::from_secs(5), gate.resumed.notified())
        .await
        .expect("the slot should reopen once the original poll returns");
    serving.abort();
}

fn ready_claims(state: &Launch) -> usize {
    state
        .claims
        .iter()
        .filter(|(slots, _)| slots.as_u64() == Some(1))
        .count()
}
