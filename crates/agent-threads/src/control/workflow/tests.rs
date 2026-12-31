use std::fs::File;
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
        .observe(build, first_attempt, StepResult::Passed)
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
            result: StepResult::Passed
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

    run_final_review(folder, second_attempt, (review, third_attempt));
}

fn run_final_review(folder: &Path, test_attempt: Uuid, (review, third_attempt): (Uuid, Uuid)) {
    let mut reopened = recover(folder);
    assert_eq!(
        reopened.steps()[1].state,
        StepState::EffectsUnconfirmed {
            attempt: test_attempt,
            acknowledged: true
        }
    );
    reopened
        .reserve(review, third_attempt)
        .expect("continue to review");
    save(folder, &reopened);
    effect(folder, review);
    reopened
        .observe(review, third_attempt, StepResult::Passed)
        .expect("known review result");
    assert_eq!(
        reopened.steps()[2].state,
        StepState::Reported {
            attempt: third_attempt,
            result: StepResult::Passed
        }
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
        workflow.observe(build, Uuid::now_v7(), StepResult::Passed),
        Err(WorkflowError::AttemptChanged)
    );
    workflow
        .observe(build, attempt, StepResult::Failed)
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
