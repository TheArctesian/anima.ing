use super::{Client, Control, Fixture, WorkflowOutcome, interactive_kit, watch, workflow};

async fn pause(
    client: &mut Client,
    fixture: &Fixture,
    paused: bool,
    expected: u32,
) -> WorkflowOutcome {
    workflow(
        client,
        Control::SetPaused {
            id: fixture.id,
            thread: fixture.thread,
            paused,
            expected,
        },
    )
    .await
}

#[tokio::test]
async fn th152_resume_requires_a_fresh_terminal_confirmation() {
    let kit = interactive_kit();
    let mut client = kit.client().await;
    watch(&mut client).await;
    let fixture = Fixture::new(&mut client, &kit.path("work")).await;
    let build = fixture.steps[0];
    let WorkflowOutcome::Prepared { session, .. } =
        workflow(&mut client, fixture.prepare(build)).await
    else {
        panic!("prepare the first step at the original revision");
    };
    let paused = pause(&mut client, &fixture, true, 0).await;
    assert!(matches!(&paused, WorkflowOutcome::Saved { state } if state.control_revision() == 1));
    assert_eq!(pause(&mut client, &fixture, true, 0).await, paused);
    assert!(matches!(
        workflow(&mut client, fixture.run(build, session)).await,
        WorkflowOutcome::Refused { .. }
    ));
    assert!(matches!(
        pause(&mut client, &fixture, false, 1).await,
        WorkflowOutcome::Saved { state } if state.control_revision() == 2
    ));
    assert!(matches!(
        workflow(&mut client, fixture.run(build, session)).await,
        WorkflowOutcome::Refused { .. }
    ));
    assert_eq!(fixture.effects(), "");
    let fresh = fixture.start(&mut client, 0, "Build").await;
    assert_ne!(fresh, session);
    fixture.receipt(&mut client, fresh, 0).await;
    assert_eq!(fixture.effects(), "Build\n");
}
