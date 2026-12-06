use std::path::{Path, PathBuf};

use agent_threads::git::{GitAction, GitOutcome, GitRefusal, RestoreFiles};

use super::super::{Bench, Caller, PERSON, THREAD, Target, checkpoint, refused, target, worktree};

const SIBLING: Target<'static> = Target {
    thread: THREAD,
    repository: "documentation",
};

async fn registered_pair(bench: &Bench) -> (PathBuf, PathBuf) {
    let primary = bench.worktree().await;
    let other = bench.project.with_file_name(SIBLING.repository);
    bench
        .git_in(
            &bench.project,
            &[
                "clone",
                "--quiet",
                "--no-hardlinks",
                bench.project.to_str().expect("fixture path"),
                other.to_str().expect("sibling fixture path"),
            ],
        )
        .await;
    let made = bench
        .engine
        .worktree(worktree::Plan {
            thread: THREAD,
            project: &other,
            base: None,
        })
        .await
        .expect("registered sibling");
    (primary, made.worktree.folder().to_owned())
}

#[tokio::test]
async fn the_restore_authority_requires_both_the_listed_root_and_the_selected_registration() {
    let bench = Bench::new().await;
    let (primary, sibling) = registered_pair(&bench).await;
    let anchor = (target().repository, primary.as_path());
    assert_eq!(bench.engine.restore_authority(SIBLING, anchor), Ok(()));
    let running = Caller {
        running: true,
        ..PERSON
    };
    let action = GitAction::RestoreFiles {
        restore: RestoreFiles::Preview { turn: 1 },
    };
    let answer = bench.engine.call(running, SIBLING, action).await;
    assert_eq!(refused(&answer), Some(&GitRefusal::Running));
    assert_eq!(
        bench
            .engine
            .restore_authority(SIBLING, (target().repository, &sibling)),
        Err(GitRefusal::NoWorktree)
    );
    assert_eq!(
        bench.engine.restore_authority(
            Target {
                repository: "unregistered",
                ..SIBLING
            },
            anchor
        ),
        Err(GitRefusal::NoWorktree)
    );
    let replaced = sibling.with_file_name("former-documentation");
    std::fs::rename(&sibling, &replaced).expect("move registered worktree");
    std::fs::create_dir(&sibling).expect("replacement root");
    std::fs::copy(replaced.join(".git"), sibling.join(".git")).expect("copy registration marker");
    assert_eq!(
        bench.engine.restore_authority(SIBLING, anchor),
        Err(GitRefusal::NoWorktree)
    );
}

async fn restore(bench: &Bench, target: Target<'_>, restore: RestoreFiles) -> GitOutcome {
    bench
        .engine
        .call(PERSON, target, GitAction::RestoreFiles { restore })
        .await
}

async fn edits(bench: &Bench, target: Target<'_>, folder: &Path) -> PathBuf {
    let path = folder.join("a.txt");
    for (turn, value) in [(1, "first"), (2, "second")] {
        std::fs::write(&path, value).expect("fixture edit");
        bench
            .engine
            .turn_ended(target, turn)
            .await
            .expect("worktree checkpoint");
    }
    path
}

async fn preview(bench: &Bench, target: Target<'_>) -> RestoreFiles {
    let GitOutcome::RestorePreview {
        preview: Some(preview),
        checkpoint,
        ..
    } = restore(bench, target, RestoreFiles::Preview { turn: 1 }).await
    else {
        panic!("reviewable checkpoint in the selected worktree")
    };
    RestoreFiles::Apply {
        turn: 1,
        preview,
        checkpoint,
    }
}

async fn apply(bench: &Bench, target: Target<'_>, action: RestoreFiles) -> RestoreFiles {
    let GitOutcome::FilesRestored { receipt } = restore(bench, target, action).await else {
        panic!("apply the selected worktree's review")
    };
    RestoreFiles::Undo { receipt }
}

#[tokio::test]
async fn preview_and_undo_proofs_stay_with_the_worktree_even_for_matching_edits() {
    let bench = Bench::new().await;
    let (primary, sibling) = registered_pair(&bench).await;
    let primary_file = edits(&bench, target(), &primary).await;
    let sibling_file = edits(&bench, SIBLING, &sibling).await;
    let primary_plan = preview(&bench, target()).await;
    let sibling_plan = preview(&bench, SIBLING).await;
    let refusal = restore(&bench, SIBLING, primary_plan.clone()).await;
    assert_eq!(refused(&refusal), Some(&GitRefusal::NotReviewed));
    assert_eq!(
        std::fs::read_to_string(&sibling_file).expect("sibling file"),
        "second"
    );
    let primary_undo = apply(&bench, target(), primary_plan).await;
    let sibling_undo = apply(&bench, SIBLING, sibling_plan).await;
    let refusal = restore(&bench, SIBLING, primary_undo).await;
    assert_eq!(refused(&refusal), Some(&GitRefusal::NotReviewed));
    assert_eq!(
        restore(&bench, SIBLING, sibling_undo).await,
        GitOutcome::RestoreUndone
    );
    assert_eq!(
        std::fs::read_to_string(&sibling_file).expect("sibling file"),
        "second"
    );
    assert_eq!(
        std::fs::read_to_string(&primary_file).expect("primary file"),
        "first"
    );
}

#[tokio::test]
async fn a_primary_undo_written_by_the_previous_runner_can_still_be_applied() {
    let bench = Bench::new().await;
    let folder = bench.worktree().await;
    let file = edits(&bench, target(), &folder).await;
    let plan = preview(&bench, target()).await;
    let _ = apply(&bench, target(), plan).await;
    let legacy = checkpoint::restore_undo_ref(THREAD);
    let scoped = format!("{legacy}-scoped");
    let previous_receipt = bench.git_own(&["rev-parse", &scoped]).await;
    bench
        .git_own(&["update-ref", &legacy, &previous_receipt])
        .await;
    bench.git_own(&["update-ref", "-d", &scoped]).await;
    let undo = RestoreFiles::Undo {
        receipt: previous_receipt,
    };
    assert_eq!(
        restore(&bench, target(), undo).await,
        GitOutcome::RestoreUndone
    );
    assert_eq!(
        std::fs::read_to_string(&file).expect("legacy worktree file"),
        "second"
    );
}
