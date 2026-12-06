//! A fresh local child keeps one identity across retries and a runner restart.

use agent_threads::control::{Action, Outcome, Refusal};
use agent_threads::drive::{Mode, Program};
use uuid::Uuid;

use super::{FIRST, MODEL, call, ended, kit, wire};
use crate::threads::git::one_commit;

#[tokio::test]
async fn th82_delegated_brief_uses_a_private_child_worktree_once() {
    let mut kit = kit();
    let project = kit.path("work");
    one_commit(&project);
    let mut calls = kit.client().await;
    let mut watch = kit.client().await;
    assert_eq!(call(&mut watch, Action::Watch).await, Outcome::Ok);
    let parent_start = call(
        &mut calls,
        Action::Start {
            program: Program::Codex,
            provider_address: None,
            folder: project.clone(),
            mode: Mode::FullAccess,
            model: Some(MODEL.to_owned()),
            effort: None,
            speed: None,
            prompt: "parent prompt only".to_owned(),
            program_path: None,
            draft: None,
            attachments: Vec::new(),
            worktree: true,
            base: None,
        },
    )
    .await;
    let Outcome::Started {
        thread: parent,
        folder: parent_folder,
    } = parent_start
    else {
        panic!("start the parent in a worktree: {parent_start:?}");
    };
    ended(&mut watch, parent, FIRST).await;
    let request = Uuid::now_v7();
    let start = |brief: &str| Action::StartChild {
        parent,
        request,
        brief: brief.to_owned(),
    };
    let child_start = call(&mut calls, start("child brief only")).await;
    let Outcome::Started {
        thread: child,
        folder: child_folder,
    } = child_start.clone()
    else {
        panic!("start the delegated child: {child_start:?}");
    };
    ended(&mut watch, child, FIRST).await;
    assert_ne!(parent, child);
    assert_ne!(parent_folder, child_folder);
    assert_ne!(project, child_folder);
    let child_turns = wire(&child_folder, "turn/start");
    assert_eq!(child_turns.len(), 1);
    assert!(child_turns[0].to_string().contains("child brief only"));
    assert!(!child_turns[0].to_string().contains("parent prompt only"));
    assert_eq!(wire(&parent_folder, "turn/start").len(), 1);
    assert_eq!(
        call(&mut calls, start("child brief only")).await,
        child_start
    );
    assert_eq!(
        call(&mut calls, start("different brief")).await,
        Outcome::Refused {
            why: Refusal::BadValue
        },
    );

    kit.end_runner();
    kit.start();
    let mut calls = kit.client().await;
    assert_eq!(
        call(&mut calls, start("child brief only")).await,
        child_start
    );
    assert_eq!(wire(&child_folder, "turn/start").len(), 1);
    let Outcome::Threads { threads, .. } = call(&mut calls, Action::List).await else {
        panic!("list the parent's and child's rows");
    };
    let matches: Vec<_> = threads
        .iter()
        .filter(|row| row.delegated_from == Some(parent))
        .collect();
    assert_eq!(matches.len(), 1);
    assert_eq!(matches[0].id, child);
    assert!(
        matches[0].lineage.is_none(),
        "a delegated writer is separate from a read-only fork"
    );
    assert_eq!(matches[0].mode, Mode::FullAccess);
}
