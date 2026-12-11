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
    let (parent, parent_folder) = start_parent(&mut calls, project.clone()).await;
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
    assert_one_isolated_brief(&project, &parent_folder, &child_folder);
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

fn assert_one_isolated_brief(
    project: &std::path::Path,
    parent_folder: &std::path::Path,
    child_folder: &std::path::Path,
) {
    assert_ne!(parent_folder, child_folder);
    assert_ne!(project, child_folder);
    let child_turns = wire(child_folder, "turn/start");
    assert_eq!(child_turns.len(), 1);
    assert!(child_turns[0].to_string().contains("child brief only"));
    assert!(!child_turns[0].to_string().contains("parent prompt only"));
    assert_eq!(wire(parent_folder, "turn/start").len(), 1);
}

#[tokio::test]
async fn th82_an_unrelated_provider_reply_does_not_confirm_the_brief() {
    let mut kit = kit();
    let project = kit.path("work");
    one_commit(&project);
    let mut calls = kit.client().await;
    let mut watch = kit.client().await;
    assert_eq!(call(&mut watch, Action::Watch).await, Outcome::Ok);
    let (parent, _) = start_parent(&mut calls, project).await;
    ended(&mut watch, parent, FIRST).await;

    let start = Action::StartChild {
        parent,
        request: Uuid::now_v7(),
        brief: "reject the delegated brief".to_owned(),
    };
    let uncertain = call(&mut calls, start.clone()).await;
    assert!(
        matches!(
            &uncertain,
            Outcome::Refused { why: Refusal::CannotChange { said } }
                if said.contains("unconfirmed")
        ),
        "{uncertain:?}"
    );
    assert_eq!(call(&mut calls, start.clone()).await, uncertain);

    kit.end_runner();
    kit.start();
    let mut calls = kit.client().await;
    assert_eq!(call(&mut calls, start).await, uncertain);
    let Outcome::Threads { threads, .. } = call(&mut calls, Action::List).await else {
        panic!("list the original child with its unconfirmed brief");
    };
    let children: Vec<_> = threads
        .into_iter()
        .filter(|row| row.delegated_from == Some(parent))
        .collect();
    assert_eq!(children.len(), 1);
    assert_eq!(wire(&children[0].folder, "turn/start").len(), 1);
}

pub(super) async fn start_parent(
    calls: &mut super::Client,
    project: std::path::PathBuf,
) -> (Uuid, std::path::PathBuf) {
    start_parent_in_mode(calls, project, Mode::FullAccess).await
}

pub(super) async fn start_parent_in_mode(
    calls: &mut super::Client,
    project: std::path::PathBuf,
    mode: Mode,
) -> (Uuid, std::path::PathBuf) {
    let parent_start = call(
        calls,
        Action::Start {
            program: Program::Codex,
            provider_address: None,
            folder: project,
            mode,
            model: Some(MODEL.to_owned()),
            effort: None,
            speed: None,
            prompt: "parent prompt only".to_owned(),
            program_path: None,
            draft: None,
            attachments: Vec::new(),
            worktree: true,
            base: None,
            profile: None,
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
    (parent, parent_folder)
}
