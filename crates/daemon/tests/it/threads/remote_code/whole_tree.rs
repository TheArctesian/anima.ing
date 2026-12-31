//! The stop of a launch with each thread below it (WKS-058), from the hub through the real runner and holder.

use agent_threads::control::RunState;

use super::super::{
    runner::Client,
    side_chat::tree_messages::{rows, until},
};
use super::*;

pub(super) const STOP: &str = "stop-everything";

#[derive(Debug, Default, PartialEq, Eq)]
pub(super) enum Stop {
    #[default]
    NotAsked,
    Asked,
    Recorded,
}

/// The stop that the hub gives until the computer answers for it.
pub(super) fn given(state: &Launch) -> Option<Value> {
    (state.stop == Stop::Asked).then(|| {
        json!({"commands":[{
            "id":STOP, "account":ACCOUNT, "device":DEVICE, "launch":LAUNCH, "thread":state.runner,
            "payload":{"kind":"stop_tree"},
        }]})
    })
}

pub(super) async fn control(State(hub): State<Hub>, Json(body): Json<Value>) -> StatusCode {
    hub.0.lock().unwrap().offer = Some(body["offer"].clone());
    StatusCode::NO_CONTENT
}

#[tokio::test]
async fn wks_058_the_stop_of_the_whole_tree_goes_from_the_hub_to_the_agent_of_the_launch() {
    let (kit, _home, _folder, hub, serving) = fixture(None).await;
    wait_for(&hub, |launch| launch.receipts == 2).await;
    let launched = hub.0.lock().unwrap().runner.expect("the launched thread");
    let mut client = kit.client().await;
    let state = async |client: &mut Client| {
        let rows = rows(client).await;
        rows.iter()
            .find(|row| row.id == launched)
            .map(|row| row.state)
    };
    assert_eq!(state(&mut client).await, Some(RunState::Idle));

    hub.0.lock().unwrap().stop = Stop::Asked;
    wait_for(&hub, |launch| launch.stop == Stop::Recorded).await;

    until("the agent of the launch ended", async || {
        state(&mut client).await == Some(RunState::Stopped)
    })
    .await;
    serving.abort();
}
