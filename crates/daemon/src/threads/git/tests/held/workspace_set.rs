use std::path::{Path, PathBuf};

use agent_threads::git::GitRefusal;

use crate::threads::git::place;
use crate::threads::git::worktree::Plan;

use super::{Bench, THREAD};

async fn second(bench: &Bench) -> PathBuf {
    let name = "documentation";
    let source = bench.project.to_str().expect("the project path");
    let parent = bench.project.parent().expect("the projects folder");
    bench
        .git_in(parent, &["clone", "--quiet", source, name])
        .await;
    parent.join(name)
}

const fn plan(project: &Path) -> Plan<'_> {
    Plan {
        thread: THREAD,
        project,
        base: None,
    }
}

#[tokio::test]
async fn a_worktree_set_keeps_the_primary_and_each_registered_sibling() {
    let bench = Bench::new().await;
    let docs = second(&bench).await;
    let plans = [plan(&bench.project), plan(&docs)];
    let pending = bench
        .engine
        .worktree_set_pending(&plans, None)
        .await
        .expect("a set");
    let folder = bench.home.join(THREAD.to_string());
    assert_eq!(pending.made().worktree.folder(), folder.join("engine"));
    let kept = pending.keep();
    assert_eq!(kept.repository, "engine");
    for member in ["engine", "documentation"] {
        let known = bench
            .engine
            .home
            .worktree(THREAD, member)
            .expect("a registered worktree");
        assert_eq!(known.folder(), folder.join(member));
        assert!(known.folder().join("a.txt").is_file());
    }
}

#[tokio::test]
async fn a_late_workspace_base_refusal_rolls_back_new_members_and_preserves_reused_members() {
    let bench = Bench::new().await;
    let docs = second(&bench).await;
    let plans = [
        plan(&bench.project),
        Plan {
            base: Some("missing-branch"),
            ..plan(&docs)
        },
    ];
    assert!(matches!(
        bench.engine.worktree_set_pending(&plans, None).await,
        Err(GitRefusal::UnknownBase)
    ));
    // Taking the same thread lease waits for the first request's undo to finish.
    let original = bench
        .engine
        .worktree_pending(plans[0], None)
        .await
        .expect("retry");
    assert!(!original.made().reused);
    let branch = place::thread_branch(THREAD);
    assert!(!docs.join(".git/refs/heads").join(branch).exists());
    let original = original.keep();
    assert!(matches!(
        bench.engine.worktree_set_pending(&plans, None).await,
        Err(GitRefusal::UnknownBase)
    ));
    assert_eq!(
        bench
            .engine
            .home
            .worktree(THREAD, "engine")
            .expect("the reused worktree"),
        original.worktree
    );
    assert!(matches!(
        bench
            .engine
            .worktree_set_pending(&[plans[0], plans[0]], None)
            .await,
        Err(GitRefusal::BadPath)
    ));
}
