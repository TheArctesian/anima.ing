use std::sync::{Arc, atomic::AtomicBool};

use agent_threads::git::{GitAction, GitOutcome, GitRefusal};
use uuid::Uuid;

use super::super::{Bench, PERSON, Run, target};
use crate::threads::git::{checkpoint::ReviewCompletion, worktree::ForkCheckpoint};

#[tokio::test]
async fn selected_fork_keeps_only_the_exact_recorded_tree_and_its_original_base() {
    let bench = Bench::new().await;
    let parent = bench.worktree().await;
    let base = bench.git_in(&parent, &["rev-parse", "HEAD"]).await;
    let checkpoint = recorded_checkpoint(&bench, &parent).await;
    std::fs::write(parent.join("a.txt"), "later contents").unwrap();
    std::fs::write(parent.join("later.txt"), "only after selected turn").unwrap();
    bench.turn_ended(2).await;
    let child = Uuid::now_v7();
    let request = |commit| ForkCheckpoint {
        source: target(),
        folder: &parent,
        turn_end: 10,
        commit,
    };
    assert!(matches!(
        bench
            .engine
            .fork_worktree_pending(request(&base), child)
            .await,
        Err(GitRefusal::UnknownCheckpoint)
    ));
    let destination = bench
        .engine
        .fork_worktree_pending(request(&checkpoint), child)
        .await
        .unwrap()
        .keep();
    let folder = destination.worktree.folder();
    assert_ne!(folder, parent);
    assert_eq!(
        std::fs::read_to_string(folder.join("a.txt")).unwrap(),
        "selected contents"
    );
    assert!(!folder.join("later.txt").exists());
    assert!(!folder.join("secret.env").exists());
    assert_eq!(bench.git_in(folder, &["rev-parse", "HEAD"]).await, base);
    assert_eq!(bench.git_in(&parent, &["rev-parse", "HEAD"]).await, base);
    let object = ["cat-file", "-e", &checkpoint];
    assert!(
        bench
            .git
            .output(Run::new(&bench.project, object).for_the_person())
            .await
            .is_err()
    );
    assert_eq!(
        std::fs::read_to_string(parent.join("a.txt")).unwrap(),
        "later contents"
    );
    assert!(parent.join("secret.env").exists());
    assert!(matches!(
        bench
            .engine
            .fork_worktree_pending(request(&checkpoint), child)
            .await,
        Err(GitRefusal::BranchExists)
    ));
}

async fn recorded_checkpoint(bench: &Bench, parent: &std::path::Path) -> String {
    std::fs::write(parent.join("a.txt"), "selected contents").unwrap();
    std::fs::write(parent.join("secret.env"), "synthetic ignored fixture").unwrap();
    bench
        .engine
        .turn_checkpoint(
            target(),
            1,
            Some(ReviewCompletion {
                sequence: 10,
                undisturbed: Arc::new(AtomicBool::new(true)),
            }),
        )
        .await
        .unwrap();
    let GitOutcome::Checkpoints { checkpoints } = bench.call(PERSON, GitAction::Checkpoints).await
    else {
        panic!("no checkpoints");
    };
    checkpoints
        .into_iter()
        .find(|entry| entry.turn_end == Some(10))
        .unwrap()
        .commit
}
