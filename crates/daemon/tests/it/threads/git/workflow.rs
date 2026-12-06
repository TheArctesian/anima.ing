//! The local workflow draft belongs to one registered worktree, including after restart.

use agent_threads::control::workflow::{
    Action as Control, Outcome as WorkflowOutcome, StepDraft, StepState, Workflow,
};
use agent_threads::control::{Action, Outcome};
use serde_json::Value;
use uuid::Uuid;

use super::{CLAUDE_TURNS, Client, Kit, one_commit, workspace::start};

mod execution;

async fn workflow(client: &mut Client, workflow: Control) -> WorkflowOutcome {
    let call = client.call(Action::LocalWorkflow { workflow }).await;
    let Outcome::LocalWorkflow { workflow } = client.done(call).await else {
        panic!("a workflow response");
    };
    workflow
}

fn reservation_at_crash(kit: &Kit, mut state: Workflow) -> (Uuid, Uuid) {
    let step = state.steps()[0].id;
    let attempt = Uuid::now_v7();
    state.reserve(step, attempt).expect("reserve first attempt");
    let file = kit.threads().join("threads.json");
    let mut record: Value =
        serde_json::from_slice(&std::fs::read(&file).expect("private thread record"))
            .expect("JSON thread record");
    record["threads"][0]["local_workflows"][0]["state"] =
        serde_json::to_value(state).expect("workflow state");
    std::fs::write(file, serde_json::to_vec(&record).expect("thread record"))
        .expect("fixture crash state");
    (step, attempt)
}

async fn create(client: &mut Client, thread: Uuid, id: Uuid) -> Workflow {
    let create = Control::Create {
        id,
        thread,
        name: "Local build and review".into(),
        steps: ["Build", "Test", "Review"]
            .map(|name| StepDraft {
                name: name.into(),
                script: Uuid::now_v7(),
                revision: Uuid::now_v7(),
            })
            .to_vec(),
    };
    let original = workflow(client, create.clone()).await;
    assert_eq!(
        workflow(client, create).await,
        original,
        "a retried create keeps the same step IDs"
    );
    let WorkflowOutcome::Saved { state } = original else {
        panic!("the registered worktree did not save a draft");
    };
    state
}

async fn acknowledge_after_restart(
    client: &mut Client,
    thread: Uuid,
    id: Uuid,
    (step, attempt): (Uuid, Uuid),
) {
    let WorkflowOutcome::Saved { state } = workflow(client, Control::Read { id, thread }).await
    else {
        panic!("the workflow was lost after restart");
    };
    assert_eq!(
        state.steps()[0].state,
        StepState::EffectsUnconfirmed {
            attempt,
            acknowledged: false
        }
    );
    assert_eq!(state.steps()[1].state, StepState::Pending);
    assert_eq!(
        workflow(client, Control::List { thread }).await,
        WorkflowOutcome::Listed {
            workflows: vec![state]
        },
    );
    let WorkflowOutcome::Saved { state } = workflow(
        client,
        Control::Acknowledge {
            id,
            thread,
            step,
            attempt,
        },
    )
    .await
    else {
        panic!("operator acknowledgement was refused");
    };
    assert_eq!(
        state.steps()[0].state,
        StepState::EffectsUnconfirmed {
            attempt,
            acknowledged: true
        }
    );
    assert_eq!(state.steps()[1].state, StepState::Pending);
}

#[tokio::test]
async fn th152_keeps_the_named_draft_and_requires_acknowledgement_for_an_uncertain_attempt() {
    let mut kit = Kit::with(CLAUDE_TURNS);
    one_commit(&kit.path("work"));
    let mut client = kit.client().await;
    let watch = client.call(Action::Watch).await;
    assert_eq!(client.done(watch).await, Outcome::Ok);
    let (thread, _) = start(&mut client, &kit.path("work"), true).await;
    let id = Uuid::now_v7();
    let state = create(&mut client, thread, id).await;
    assert!(matches!(
        workflow(
            &mut client,
            Control::Read {
                id,
                thread: Uuid::now_v7()
            }
        )
        .await,
        WorkflowOutcome::Refused { .. },
    ));
    kit.end_runner();
    let reservation = reservation_at_crash(&kit, state);
    kit.start();
    let mut client = kit.client().await;
    acknowledge_after_restart(&mut client, thread, id, reservation).await;
}
