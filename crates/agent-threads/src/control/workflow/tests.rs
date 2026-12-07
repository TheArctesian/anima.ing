use std::fs::{self, File};
use std::io::Write as _;
use std::path::Path;

use super::{StepDraft, StepResult, StepState, Workflow, WorkflowError};
use uuid::Uuid;

fn sample() -> Workflow {
    Workflow::new(
        Uuid::now_v7(),
        "Local build and review",
        ["Build", "Test", "Review"]
            .map(|name| StepDraft {
                name: name.to_owned(),
                script: Uuid::now_v7(),
                revision: Uuid::now_v7(),
            })
            .to_vec(),
    )
    .expect("named local workflow")
}

fn save(folder: &Path, workflow: &Workflow) {
    let mut staged = tempfile::NamedTempFile::new_in(folder).expect("temporary record");
    serde_json::to_writer(&mut staged, workflow).expect("workflow record");
    staged.as_file().sync_all().expect("sync record");
    staged
        .persist(folder.join("workflow.json"))
        .expect("publish record");
}

fn recover(folder: &Path) -> Workflow {
    let mut workflow: Workflow =
        serde_json::from_reader(File::open(folder.join("workflow.json")).expect("saved workflow"))
            .expect("read workflow");
    workflow.recovering();
    workflow
}

fn effect(folder: &Path, step: Uuid) {
    let mut file =
        File::create_new(folder.join(step.to_string())).expect("the fixture effect runs only once");
    writeln!(file, "{step}").expect("execute the fixture effect");
    file.sync_all().expect("sync effect");
}

fn run_through_uncertain_test(folder: &Path) -> [(Uuid, Uuid); 3] {
    let workflow = sample();
    let build = workflow.steps()[0].id;
    let test = workflow.steps()[1].id;
    let review = workflow.steps()[2].id;
    let [first_attempt, second_attempt, third_attempt] = std::array::from_fn(|_| Uuid::now_v7());
    save(folder, &workflow);
    let mut reopened = recover(folder);
    assert_eq!(
        reopened, workflow,
        "a crash before reserve keeps the steps pending"
    );
    reopened
        .reserve(build, first_attempt)
        .expect("reserve build");
    save(folder, &reopened);
    effect(folder, build);
    reopened
        .observe(build, first_attempt, 0)
        .expect("known build result");
    reopened
        .reserve(test, second_attempt)
        .expect("reserve tests");
    save(folder, &reopened);
    effect(folder, test);
    [
        (build, first_attempt),
        (test, second_attempt),
        (review, third_attempt),
    ]
}

#[test]
fn local_named_steps_stop_on_an_ambiguous_effect_and_continue_only_to_the_following_step() {
    let directory = tempfile::tempdir().expect("fixture folder");
    let folder = directory.path();
    let [
        (_, first_attempt),
        (test, second_attempt),
        (review, third_attempt),
    ] = run_through_uncertain_test(folder);

    let mut reopened = recover(folder);
    assert_eq!(
        reopened.steps()[0].state,
        StepState::Reported {
            attempt: first_attempt,
            result: StepResult::Passed,
            exit_code: Some(0),
        }
    );
    assert_eq!(
        reopened.steps()[1].state,
        StepState::EffectsUnconfirmed {
            attempt: second_attempt,
            acknowledged: false
        }
    );
    assert_eq!(
        reopened.reserve(test, Uuid::now_v7()),
        Err(WorkflowError::CannotReserve)
    );
    assert_eq!(
        reopened.reserve(review, third_attempt),
        Err(WorkflowError::CannotReserve)
    );
    assert_eq!(
        reopened.acknowledge(test, third_attempt),
        Err(WorkflowError::AttemptChanged)
    );
    reopened
        .acknowledge(test, second_attempt)
        .expect("operator acknowledges this attempt");
    save(folder, &reopened);

    run_final_review(folder, (test, second_attempt), (review, third_attempt));
}

fn run_final_review(folder: &Path, test: (Uuid, Uuid), (review, third_attempt): (Uuid, Uuid)) {
    let mut reopened = recover(folder);
    assert_eq!(
        reopened.steps()[1].state,
        StepState::EffectsUnconfirmed {
            attempt: test.1,
            acknowledged: true
        }
    );
    reopened
        .reserve(review, third_attempt)
        .expect("continue to review");
    save(folder, &reopened);
    effect(folder, review);
    reopened
        .observe(review, third_attempt, 0)
        .expect("known review result");
    assert!(
        fs::read_to_string(folder.join(test.0.to_string()))
            .expect("test effect")
            .contains(&test.0.to_string())
    );
}

#[test]
fn a_late_matching_receipt_can_resolve_uncertainty_but_a_failure_does_not_unlock_the_next_step() {
    let mut workflow = sample();
    let build = workflow.steps()[0].id;
    let test = workflow.steps()[1].id;
    let attempt = Uuid::now_v7();
    workflow.reserve(build, attempt).expect("reserve build");
    workflow.recovering();
    assert_eq!(
        workflow.observe(build, Uuid::now_v7(), 0),
        Err(WorkflowError::AttemptChanged)
    );
    workflow
        .observe(build, attempt, 1)
        .expect("matching late failure");
    assert_eq!(
        workflow.acknowledge(build, attempt),
        Err(WorkflowError::AttemptChanged)
    );
    assert_eq!(
        workflow.reserve(test, Uuid::now_v7()),
        Err(WorkflowError::CannotReserve)
    );
}

#[test]
fn a_pause_survives_restart_and_fences_new_steps_without_losing_the_running_result() {
    let dir = tempfile::tempdir().expect("fixture folder");
    let mut flow = sample();
    let build = flow.steps()[0].id;
    let test = flow.steps()[1].id;
    let attempt = Uuid::now_v7();

    flow.reserve(build, attempt).expect("already running");
    flow.set_paused(true, 0).expect("pause while build runs");
    flow.set_paused(true, 0).expect("retry the lost response");
    assert_eq!(flow.control_revision(), 1);
    save(dir.path(), &flow);

    let mut reopened = recover(dir.path());
    reopened
        .observe(build, attempt, 0)
        .expect("record the original result");
    assert!(reopened.next_pending().is_none());
    assert_eq!(
        reopened.reserve(test, Uuid::now_v7()),
        Err(WorkflowError::CannotReserve)
    );
    reopened.set_paused(false, 1).expect("resume explicitly");
    assert_eq!(
        reopened.set_paused(true, 0),
        Err(WorkflowError::ControlChanged)
    );
    assert_eq!(reopened.next_pending().map(|step| step.id), Some(test));
    reopened
        .reserve(test, Uuid::now_v7())
        .expect("reserve only the next step");
}

#[test]
fn older_workflow_records_reopen_after_a_reported_step_without_a_pause() {
    let mut flow = sample();
    let build = flow.steps()[0].id;
    let test = flow.steps()[1].id;
    let attempt = Uuid::now_v7();
    flow.reserve(build, attempt).expect("reserve build");
    flow.observe(build, attempt, 0)
        .expect("record build result");
    let mut old = serde_json::to_value(&flow).expect("workflow record");
    old.as_object_mut().expect("object").remove("control");
    old["steps"][0]["state"]
        .as_object_mut()
        .expect("reported state")
        .remove("exit_code");
    let mut restored: Workflow = serde_json::from_value(old).expect("load older record");
    assert_eq!(
        restored.steps()[0].state,
        StepState::Reported {
            attempt,
            result: StepResult::Passed,
            exit_code: None,
        }
    );
    assert_eq!(restored.control_revision(), 0);
    assert_eq!(restored.next_pending().map(|step| step.id), Some(test));
    assert_eq!(
        restored.reserve(build, Uuid::now_v7()),
        Err(WorkflowError::CannotReserve)
    );
}
