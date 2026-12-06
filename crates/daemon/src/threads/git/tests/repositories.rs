use std::path::{Path, PathBuf};

use agent_threads::git::Scope;
use agent_threads::git::workspace::Outcome;
use uuid::Uuid;

use super::{Bench, THREAD, Target, target, worktree};

async fn make(bench: &Bench, thread: Uuid, name: &str) -> PathBuf {
    let project = bench.project.with_file_name(name);
    bench
        .git_in(
            bench.project.parent().expect("projects"),
            &[
                "clone",
                "--quiet",
                bench.project.to_str().expect("project path"),
                name,
            ],
        )
        .await;
    bench
        .engine
        .worktree(worktree::Plan {
            thread,
            project: &project,
            base: None,
        })
        .await
        .expect("registered worktree")
        .worktree
        .folder()
        .to_owned()
}

async fn patch(bench: &Bench, target: Target<'_>, folder: &Path, line: &str) -> String {
    std::fs::write(folder.join("a.txt"), format!("{line}\n")).expect("a change");
    let Outcome::Ready { changes, .. } = bench
        .engine
        .workspace_changes(target, (Scope::Uncommitted, None))
        .await
    else {
        panic!("expected a change from the selected repository");
    };
    changes
        .files
        .into_iter()
        .find(|file| file.path == "a.txt")
        .and_then(|file| file.patch)
        .expect("a textual patch")
}

#[tokio::test]
async fn repositories_and_patches_stay_in_the_registered_thread_and_folder() {
    let bench = Bench::new().await;
    let primary = bench.worktree().await;
    let second = make(&bench, THREAD, "docs").await;
    let other = Uuid::now_v7();
    make(&bench, other, "foreign").await;
    let found = bench
        .engine
        .workspace_repositories(THREAD)
        .expect("owned repositories");
    assert_eq!(
        found
            .iter()
            .map(|item| (item.name.as_str(), item.folder.as_path()))
            .collect::<Vec<_>>(),
        [("docs", second.as_path()), ("engine", primary.as_path())]
    );
    for repository in ["foreign", "../foreign"] {
        assert!(
            bench
                .engine
                .selected_repository(Target {
                    thread: THREAD,
                    repository
                })
                .is_err()
        );
    }
    let docs = Target {
        thread: THREAD,
        repository: "docs",
    };
    let primary_changes = patch(&bench, target(), &primary, "primary only").await;
    let secondary_changes = patch(&bench, docs, &second, "secondary only").await;
    assert!(
        primary_changes.contains("+primary only") && !primary_changes.contains("secondary only")
    );
    assert!(
        secondary_changes.contains("+secondary only")
            && !secondary_changes.contains("primary only")
    );
    let moved = second.with_file_name("previous-docs");
    std::fs::rename(&second, &moved).expect("move the registered folder");
    std::fs::create_dir(&second).expect("replace the folder");
    std::fs::copy(moved.join(".git"), second.join(".git"))
        .expect("retain the same metadata pointer");
    assert!(bench.engine.selected_repository(docs).is_err());
    assert_eq!(
        bench
            .engine
            .workspace_repositories(THREAD)
            .expect("primary stays registered")
            .len(),
        1
    );
}
