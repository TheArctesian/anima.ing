use std::path::{Path, PathBuf};
use std::time::Duration;

use agent_threads::control::terminal::scripts::{ScriptAction, ScriptDraft, ScriptRunStatus};
use agent_threads::control::terminal::{Action as TerminalAction, Outcome as TerminalOutcome};
use agent_threads::control::workflow::StepResult;

use super::{Action, Client, Control, Kit, Outcome, StepDraft, StepState, Uuid, Workflow};
use super::{WorkflowOutcome, start, workflow};
use crate::threads::git::terminal::{interactive_kit, terminal, watch};

mod pause;

struct Fixture {
    thread: Uuid,
    root: PathBuf,
    id: Uuid,
    steps: [Uuid; 3],
}

impl Fixture {
    async fn new(client: &mut Client, project: &Path) -> Self {
        let (thread, root) = start(client, project, true).await;
        let id = Uuid::now_v7();
        let mut recipes = Vec::new();
        for (name, command) in [
            ("Build", "printf 'Build\n' >> workflow-effects"),
            ("Test", "printf 'Test\n' >> workflow-effects; exec sleep 30"),
            ("Review", "printf 'Review\n' >> workflow-effects; exit 7"),
        ] {
            recipes.push(Self::save_script(client, thread, &root, (name, command)).await);
        }
        let WorkflowOutcome::Saved { state } = workflow(
            client,
            Control::Create {
                id,
                thread,
                name: "Build, test and review".into(),
                steps: recipes,
            },
        )
        .await
        else {
            panic!("workflow saved");
        };
        let [build, test, review] = state.steps() else {
            panic!("three named steps");
        };
        Self {
            thread,
            root,
            id,
            steps: [build.id, test.id, review.id],
        }
    }

    async fn save_script(
        client: &mut Client,
        thread: Uuid,
        worktree: &Path,
        (name, command): (&str, &str),
    ) -> StepDraft {
        let id = Uuid::now_v7();
        let TerminalOutcome::ProjectScripts { scripts, .. } = terminal(
            client,
            TerminalAction::ProjectScripts {
                thread,
                worktree: worktree.into(),
                action: ScriptAction::Save {
                    draft: ScriptDraft {
                        id,
                        name: name.into(),
                        command: command.into(),
                    },
                    previous: None,
                },
            },
        )
        .await
        else {
            panic!("script saved");
        };
        StepDraft {
            name: name.into(),
            script: id,
            revision: scripts
                .iter()
                .find(|script| script.draft.id == id)
                .expect("saved exact script")
                .revision,
        }
    }

    fn prepare(&self, step: Uuid) -> Control {
        Control::Prepare {
            id: self.id,
            thread: self.thread,
            step,
        }
    }

    fn run(&self, step: Uuid, session: Uuid) -> Control {
        Control::Run {
            id: self.id,
            thread: self.thread,
            step,
            session,
        }
    }

    async fn start(&self, client: &mut Client, index: usize, name: &str) -> Uuid {
        let expected = self.steps[index];
        let WorkflowOutcome::Prepared {
            step,
            session,
            script,
        } = workflow(client, self.prepare(expected)).await
        else {
            panic!("review a terminal script");
        };
        assert_eq!(step, expected);
        assert_eq!(script.draft.name, name);
        assert!(script.draft.command.contains("workflow-effects"));
        let run = self.run(step, session);
        let WorkflowOutcome::Saved { state } = workflow(client, run).await else {
            panic!("run the confirmed workflow step");
        };
        assert_eq!(
            state.steps()[index].state,
            StepState::Reserved { attempt: session }
        );
        session
    }

    async fn read(&self, client: &mut Client) -> Workflow {
        let WorkflowOutcome::Saved { state } = workflow(
            client,
            Control::Read {
                id: self.id,
                thread: self.thread,
            },
        )
        .await
        else {
            panic!("read the durable workflow");
        };
        state
    }

    async fn receipt(&self, client: &mut Client, session: Uuid, code: i32) {
        wait_for(async || {
            matches!(
                terminal(client, TerminalAction::ProjectScripts {
                    thread: self.thread,
                    worktree: self.root.clone(),
                    action: ScriptAction::Status { session },
                }).await,
                TerminalOutcome::ScriptStatus { session: actual, status: ScriptRunStatus::Exited { code: exit } }
                    if actual == session && exit == code
            )
        })
        .await;
    }

    fn effects(&self) -> String {
        std::fs::read_to_string(self.root.join("workflow-effects")).unwrap_or_default()
    }
}

async fn wait_for(mut condition: impl AsyncFnMut() -> bool) {
    tokio::time::timeout(Duration::from_secs(6), async {
        while !condition().await {
            tokio::time::sleep(Duration::from_millis(25)).await;
        }
    })
    .await
    .expect("the disposable workflow effect or receipt became visible");
}

#[tokio::test]
async fn th152_uses_exact_terminal_receipts_without_repeating_a_workflow_effect() {
    let mut kit = interactive_kit();
    let mut client = kit.client().await;
    watch(&mut client).await;
    let check = client.call(Action::Version).await;
    assert!(matches!(
        client.done(check).await,
        Outcome::Version {
            workflow_runs: true,
            ..
        },
    ));
    let fixture = Fixture::new(&mut client, &kit.path("work")).await;
    let [build_step, test_step, _] = fixture.steps;
    assert!(matches!(
        workflow(&mut client, fixture.run(build_step, Uuid::now_v7())).await,
        WorkflowOutcome::Refused { .. }
    ));
    assert!(matches!(
        workflow(&mut client, fixture.prepare(test_step)).await,
        WorkflowOutcome::Refused { .. }
    ));
    assert_eq!(fixture.effects(), "");

    let client = finish_build(&mut kit, client, &fixture).await;
    let (mut client, test) = finish_test(&mut kit, client, &fixture).await;
    assert!(matches!(
        workflow(
            &mut client,
            Control::Acknowledge {
                id: fixture.id,
                thread: fixture.thread,
                step: test_step,
                attempt: test,
            }
        )
        .await,
        WorkflowOutcome::Saved { .. }
    ));
    let review = fixture.start(&mut client, 2, "Review").await;
    fixture.receipt(&mut client, review, 7).await;
    let finished = fixture.read(&mut client).await;
    assert_eq!(
        finished.steps()[2].state,
        StepState::Reported {
            attempt: review,
            result: StepResult::Failed,
            exit_code: Some(7),
        }
    );
    assert_eq!(fixture.effects(), "Build\nTest\nReview\n");
}

async fn finish_build(kit: &mut Kit, mut client: Client, fixture: &Fixture) -> Client {
    let build = fixture.start(&mut client, 0, "Build").await;
    fixture.receipt(&mut client, build, 0).await;
    // Restart after the terminal saved its result but before the workflow read.
    kit.end_runner();
    kit.start();
    let mut client = kit.client().await;
    let after_build = fixture.read(&mut client).await;
    assert_eq!(
        after_build.steps()[0].state,
        StepState::Reported {
            attempt: build,
            result: StepResult::Passed,
            exit_code: Some(0),
        }
    );
    assert_eq!(
        workflow(&mut client, fixture.run(fixture.steps[0], build)).await,
        WorkflowOutcome::Saved { state: after_build }
    );
    assert_eq!(fixture.effects(), "Build\n");
    client
}

async fn finish_test(kit: &mut Kit, mut client: Client, fixture: &Fixture) -> (Client, Uuid) {
    let [_, test_step, review_step] = fixture.steps;
    let test = fixture.start(&mut client, 1, "Test").await;
    wait_for(async || fixture.effects() == "Build\nTest\n").await;
    kit.end_runner();
    kit.start();
    let mut client = kit.client().await;
    let interrupted = fixture.read(&mut client).await;
    assert_eq!(
        interrupted.steps()[1].state,
        StepState::EffectsUnconfirmed {
            attempt: test,
            acknowledged: false
        }
    );
    assert_eq!(interrupted.steps()[2].state, StepState::Pending);
    assert!(matches!(
        workflow(&mut client, fixture.prepare(review_step)).await,
        WorkflowOutcome::Refused { .. }
    ));
    assert_eq!(
        workflow(&mut client, fixture.run(test_step, test)).await,
        WorkflowOutcome::Saved { state: interrupted }
    );
    assert_eq!(fixture.effects(), "Build\nTest\n");

    (client, test)
}
