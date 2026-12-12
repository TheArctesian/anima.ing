//! The changes of a turn and the revert to a checkpoint.

use agent_threads::git::{ChangeKind, GitAction, GitOutcome, GitRefusal, RestoreFiles, Scope};

use super::{Bench, PERSON, refused};
use crate::threads::git::Caller;

#[tokio::test]
async fn the_changes_of_a_turn_of_the_thread_and_of_now_have_files_counts_and_patches() {
    let bench = Bench::new().await;
    let folder = bench.worktree().await;
    std::fs::write(folder.join("a.txt"), "one\ntwo\n").expect("a file");
    bench.turn_ended(1).await;
    std::fs::write(folder.join("b.txt"), "b\n").expect("a file");
    bench.turn_ended(2).await;
    let changes = |scope| GitAction::Changes {
        scope,
        ignore_whitespace: false,
    };
    let GitOutcome::Changes(turn) = bench.call(PERSON, changes(Scope::Turn { turn: 2 })).await
    else {
        panic!("no changes of the turn");
    };
    assert_eq!(turn.files.len(), 1);
    assert_eq!(
        (turn.files[0].path.as_str(), turn.files[0].kind),
        ("b.txt", ChangeKind::Added)
    );
    assert!(
        turn.files[0]
            .patch
            .as_deref()
            .is_some_and(|patch| patch.contains("+b"))
    );
    let GitOutcome::Changes(thread) = bench.call(PERSON, changes(Scope::Thread)).await else {
        panic!("no changes of the thread");
    };
    assert_eq!(
        (thread.files.len(), thread.additions, thread.deletions),
        (2, 2, 0)
    );
    let GitOutcome::Changes(now) = bench.call(PERSON, changes(Scope::Uncommitted)).await else {
        panic!("no changes of now");
    };
    assert_eq!(
        now.files.len(),
        2,
        "a new file that is not staged is a change too"
    );
    let none = bench.call(PERSON, changes(Scope::Turn { turn: 9 })).await;
    assert_eq!(refused(&none), Some(&GitRefusal::UnknownCheckpoint));
}

#[tokio::test]
async fn a_revert_puts_the_files_back_and_keeps_what_was_there_for_an_undo() {
    let bench = Bench::new().await;
    let folder = bench.worktree().await;
    std::fs::write(folder.join("a.txt"), "turn one\n").expect("a file");
    bench.turn_ended(1).await;
    std::fs::write(folder.join("a.txt"), "turn two\n").expect("a file");
    std::fs::write(folder.join("later.txt"), "later\n").expect("a file");
    std::fs::write(folder.join("secret.env"), "TOKEN=1\n").expect("a file");
    bench.turn_ended(2).await;
    let head = bench.git_in(&folder, &["rev-parse", "HEAD"]).await;
    let busy = Caller {
        running: true,
        ..PERSON
    };
    let while_running = bench.call(busy, GitAction::Revert { turn: 1 }).await;
    assert_eq!(refused(&while_running), Some(&GitRefusal::Running));
    let GitOutcome::Reverted { undo, .. } = bench.call(PERSON, GitAction::Revert { turn: 1 }).await
    else {
        panic!("no revert");
    };
    assert_eq!(
        std::fs::read_to_string(folder.join("a.txt"))
            .ok()
            .as_deref(),
        Some("turn one\n")
    );
    assert!(!folder.join("later.txt").exists());
    assert!(
        folder.join("secret.env").exists(),
        "an ignored file is not removed"
    );
    assert_eq!(bench.git_in(&folder, &["rev-parse", "HEAD"]).await, head);
    let kept = bench.git_own(&["show", &format!("{undo}:later.txt")]).await;
    // Nothing of before the revert is staged in the index that the agent reads.
    let staged = ["diff", "--cached", "--name-only"];
    assert_eq!(bench.git_in(&folder, &staged).await, "");
    assert_eq!(kept, "later");
    let GitOutcome::Checkpoints { checkpoints } = bench.call(PERSON, GitAction::Checkpoints).await
    else {
        panic!("no list");
    };
    assert_eq!(checkpoints.len(), 2, "the checkpoint of turn 2 is gone");
    let unknown = bench.call(PERSON, GitAction::Revert { turn: 7 }).await;
    assert_eq!(refused(&unknown), Some(&GitRefusal::UnknownCheckpoint));
}

#[cfg(unix)]
#[tokio::test]
async fn tc7_review_groups_the_delete_and_add_of_a_regular_file_becoming_a_link() {
    let bench = Bench::new().await;
    let folder = bench.worktree().await;
    std::fs::remove_file(folder.join("a.txt")).expect("replace the file");
    std::os::unix::fs::symlink("new-target", folder.join("a.txt")).expect("a symbolic link");
    let GitOutcome::Changes(changes) = bench
        .call(
            PERSON,
            GitAction::Changes {
                scope: Scope::Uncommitted,
                ignore_whitespace: false,
            },
        )
        .await
    else {
        panic!("expected the changes");
    };
    let patch = changes.files[0]
        .patch
        .as_deref()
        .expect("the complete type change");
    assert_eq!(changes.files.len(), 1);
    assert!(patch.contains("deleted file mode 100644"), "{patch}");
    assert!(patch.contains("new file mode 120000"), "{patch}");
    assert!(changes.snapshot.is_some());
}

#[tokio::test]
async fn reviewed_file_restore_preserves_checkpoints_and_undo_refuses_intervening_edits() {
    let bench = Bench::new().await;
    let folder = bench.worktree().await;
    let path = folder.join("a.txt");
    std::fs::write(&path, "first").expect("write the first turn");
    bench.turn_ended(1).await;
    std::fs::write(&path, "second").expect("write the second turn");
    bench.turn_ended(2).await;
    let action = |restore| GitAction::RestoreFiles { restore };
    let GitOutcome::RestorePreview {
        checkpoint,
        preview: Some(preview),
        changes,
        ..
    } = bench
        .call(PERSON, action(RestoreFiles::Preview { turn: 1 }))
        .await
    else {
        panic!("preview of registered worktree");
    };
    assert!(
        changes.files[0]
            .patch
            .as_deref()
            .is_some_and(|patch| patch.contains("+first"))
    );
    let apply = action(RestoreFiles::Apply {
        turn: 1,
        preview,
        checkpoint,
    });
    refuses_stale_restore(&bench, &path, "newer draft", apply.clone()).await;
    std::fs::write(&path, "second").expect("return to reviewed state");
    let GitOutcome::FilesRestored { receipt } = bench.call(PERSON, apply).await else {
        panic!("file restore with undo");
    };
    assert_eq!(
        std::fs::read_to_string(&path).expect("first checkpoint"),
        "first"
    );
    let GitOutcome::Checkpoints { checkpoints } = bench.call(PERSON, GitAction::Checkpoints).await
    else {
        panic!("thread checkpoint history");
    };
    assert_eq!(
        checkpoints
            .iter()
            .map(|checkpoint| checkpoint.turn)
            .collect::<Vec<_>>(),
        [0, 1, 2]
    );
    let undo = action(RestoreFiles::Undo { receipt });
    refuses_stale_restore(&bench, &path, "later work", undo.clone()).await;
    std::fs::write(&path, "first").expect("return to restored state");
    assert_eq!(bench.call(PERSON, undo).await, GitOutcome::RestoreUndone);
    assert_eq!(
        std::fs::read_to_string(&path).expect("undo recovered worktree"),
        "second"
    );
}

async fn refuses_stale_restore(
    bench: &Bench,
    path: &std::path::Path,
    newer: &str,
    action: GitAction,
) {
    std::fs::write(path, newer).expect("edit after review");
    let answer = bench.call(PERSON, action).await;
    assert_eq!(refused(&answer), Some(&GitRefusal::NotReviewed));
    assert_eq!(
        std::fs::read_to_string(path).expect("later work stays"),
        newer
    );
}

#[tokio::test]
async fn desktop_commit_review_never_authorizes_a_partial_patch() {
    let bench = Bench::new().await;
    let worktree = bench.worktree().await;
    let path = worktree.join("a.txt");
    std::fs::write(&path, "visible patch\n").expect("a complete patch");
    let GitOutcome::Changes(complete) = bench.call(PERSON, GitAction::ReviewCommit).await else {
        panic!("the desktop commit review");
    };
    assert!(!complete.truncated);
    let snapshot = complete.snapshot.expect("the full patch can be reviewed");
    assert!(
        complete.files[0]
            .patch
            .as_deref()
            .is_some_and(|patch| patch.contains("+visible patch"))
    );
    std::fs::write(&path, "new line\n".repeat(1_600))
        .expect("a preview larger than the display limit");
    let GitOutcome::Changes(partial) = bench.call(PERSON, GitAction::ReviewCommit).await else {
        panic!("the bounded incomplete preview");
    };
    assert!(partial.truncated);
    assert!(partial.snapshot.is_none());
    assert!(partial.files[0].patch.is_none());
    assert!(matches!(
        bench
            .call(PERSON, super::trusted::commit(&snapshot, None))
            .await,
        GitOutcome::Committed { .. }
    ));
    assert_eq!(
        std::fs::read_to_string(path).expect("newer edits remain in the worktree"),
        "new line\n".repeat(1_600)
    );
}

/// THR-202: the facts of Git that a check of "done" reads, of the repository of the person.
#[tokio::test]
async fn thr_202_a_fact_of_done_reads_the_branches_of_the_person_and_the_worktree() {
    use crate::threads::git::status::Fact;
    let bench = Bench::new().await;
    let folder = bench.worktree().await;
    let after = Fact::AfterBase { base: "main" };
    assert_eq!(
        bench.engine.fact(super::target(), after).await,
        Ok(Some(false))
    );
    std::fs::write(folder.join("c.txt"), "c\n").expect("a file");
    bench.git_in(&folder, &["add", "c.txt"]).await;
    bench
        .git_in(
            &folder,
            &[
                "-c",
                "user.name=Ada",
                "-c",
                "user.email=ada@example.invalid",
                "commit",
                "--quiet",
                "--message=c",
            ],
        )
        .await;
    assert_eq!(
        bench.engine.fact(super::target(), after).await,
        Ok(Some(true))
    );

    bench.git_in(&bench.project, &["branch", "feature"]).await;
    let merged = Fact::Merged {
        branch: "feature",
        into: "main",
    };
    assert_eq!(
        bench.engine.fact(super::target(), merged).await,
        Ok(Some(true))
    );
    std::fs::write(bench.project.join("d.txt"), "d\n").expect("a file");
    bench
        .git_in(&bench.project, &["switch", "--quiet", "feature"])
        .await;
    bench.git_in(&bench.project, &["add", "d.txt"]).await;
    bench
        .git_in(&bench.project, &["commit", "--quiet", "--message=d"])
        .await;
    assert_eq!(
        bench.engine.fact(super::target(), merged).await,
        Ok(Some(false))
    );
    let missing = Fact::Merged {
        branch: "nowhere",
        into: "main",
    };
    assert_eq!(bench.engine.fact(super::target(), missing).await, Ok(None));
}
