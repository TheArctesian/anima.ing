use std::path::Path;
use std::time::Duration;

use agent_threads::control::terminal::scripts::{
    Script, ScriptAction, ScriptDraft, ScriptRunStatus,
};

use super::{
    Client, SessionAction, Term, Terminal, Uuid, interactive_kit, named, start, substitute_folder,
    terminal, watch,
};

type Workspace<'a> = (Uuid, &'a Path);

fn script((thread, worktree): Workspace<'_>, action: ScriptAction) -> Term {
    Term::ProjectScripts {
        thread,
        worktree: worktree.to_owned(),
        action,
    }
}

fn launch(workspace: Workspace<'_>, recipe: &Script, session: Uuid) -> Term {
    script(
        workspace,
        ScriptAction::Run {
            id: recipe.draft.id,
            revision: recipe.revision,
            session,
            rows: 24,
            cols: 80,
        },
    )
}

#[tokio::test]
async fn th68_script_launch_is_bound_to_its_worktree_recipe_and_one_use_ticket() {
    let mut kit = interactive_kit();
    let mut client = kit.client().await;
    watch(&mut client).await;
    let project = kit.path("work");
    let (thread, root) = start(&mut client, &project, true).await;
    let (other_thread, other_root) = start(&mut client, &project, true).await;
    let workspace = (thread, root.as_path());
    let other = (other_thread, other_root.as_path());
    let saved = save_and_check_catalog(&mut client, workspace, other).await;
    let session = prepare_and_run(&mut client, workspace, &saved).await;
    verify_retained_output(&mut client, workspace, other.0, session).await;
    assert_status(
        &mut client,
        workspace,
        session,
        ScriptRunStatus::Exited { code: 7 },
    )
    .await;
    drop(client);
    kit.end_runner();
    kit.start();
    let mut client = kit.client().await;
    watch(&mut client).await;
    assert!(matches!(
        terminal(&mut client, launch(workspace, &saved, session)).await,
        Terminal::Refused { words } if words.contains("already submitted")
    ));
    assert_status(
        &mut client,
        workspace,
        session,
        ScriptRunStatus::Exited { code: 7 },
    )
    .await;
    tokio::time::sleep(Duration::from_millis(1100)).await;
    assert_eq!(
        std::fs::read_to_string(root.join("runs")).unwrap(),
        "launch\n"
    );
    assert!(!root.join("escaped").exists());
}

async fn save_and_check_catalog(
    client: &mut Client,
    workspace: Workspace<'_>,
    other: Workspace<'_>,
) -> Script {
    let draft = ScriptDraft {
        id: Uuid::from_u128(11),
        name: "Show workspace".into(),
        command: concat!(
            "printf 'SCRIPT=%s X=%s\\n' \"$PWD\" \"${ANIMA_TEST_SECRET-unset}\"\n",
            "printf 'launch\\n' >> runs\n",
            "(trap '' HUP; sleep 1; touch escaped) &\n",
            "exit 7\n",
        )
        .into(),
    };
    let save = script(
        workspace,
        ScriptAction::Save {
            draft,
            previous: None,
        },
    );
    let Terminal::ProjectScripts {
        scripts, worktree, ..
    } = terminal(client, save).await
    else {
        panic!("script saved");
    };
    assert_eq!(worktree, workspace.1);
    let [saved] = scripts.as_slice() else {
        panic!("one saved script");
    };
    let wrong_root = script((workspace.0, other.1), ScriptAction::List);
    assert!(matches!(
        terminal(client, wrong_root).await,
        Terminal::Refused { .. }
    ));
    assert!(matches!(
        terminal(client, script(other, ScriptAction::List)).await,
        Terminal::ProjectScripts { scripts: shared, .. } if shared == scripts
    ));
    saved.clone()
}

async fn prepare_and_run(client: &mut Client, workspace: Workspace<'_>, saved: &Script) -> Uuid {
    let prepared = script(
        workspace,
        ScriptAction::Prepare {
            id: saved.draft.id,
            revision: saved.revision,
        },
    );
    let Terminal::ScriptPrepared { session } = terminal(client, prepared).await else {
        panic!("script launch prepared");
    };
    let mut old = saved.clone();
    old.revision = Uuid::from_u128(13);
    for refused in [
        launch(workspace, &old, session),
        launch(workspace, saved, Uuid::from_u128(12)),
    ] {
        assert!(matches!(
            terminal(client, refused).await,
            Terminal::Refused { .. }
        ));
    }
    assert_eq!(
        terminal(client, launch(workspace, saved, session)).await,
        Terminal::Ready
    );
    session
}

async fn completed_output(client: &mut Client, read: &Term) -> Vec<u8> {
    tokio::time::timeout(Duration::from_secs(4), async {
        loop {
            match terminal(client, read.clone()).await {
                Terminal::Chunk {
                    bytes, ended: true, ..
                } => break bytes,
                Terminal::Chunk { .. } => tokio::time::sleep(Duration::from_millis(25)).await,
                other => panic!("script output: {other:?}"),
            }
        }
    })
    .await
    .expect("the short command finished")
}

async fn verify_retained_output(
    client: &mut Client,
    (thread, root): Workspace<'_>,
    other: Uuid,
    session: Uuid,
) {
    let attach = SessionAction::Attach { rows: 24, cols: 80 };
    assert!(matches!(
        terminal(client, named(other, session, attach.clone())).await,
        Terminal::Refused { .. }
    ));
    let read = named(thread, session, SessionAction::Read { after: 0 });
    let output = completed_output(client, &read).await;
    assert_eq!(
        terminal(client, named(thread, session, attach)).await,
        Terminal::Ready
    );
    assert!(
        String::from_utf8_lossy(&output).contains(&format!("SCRIPT={} X=unset", root.display()))
    );
    let open = Term::Open {
        thread: other,
        rows: 24,
        cols: 80,
    };
    assert_eq!(terminal(client, open).await, Terminal::Ready);
    assert_eq!(completed_output(client, &read).await, output);
    assert_eq!(
        terminal(client, Term::ListSessionHistory { thread }).await,
        Terminal::SessionHistory {
            running: vec![],
            completed: vec![session]
        }
    );
    revoke_retained_output(client, root, read).await;
}

async fn revoke_retained_output(client: &mut Client, root: &Path, read: Term) {
    substitute_folder(root);
    tokio::time::timeout(Duration::from_secs(6), async {
        while !matches!(
            terminal(client, read.clone()).await,
            Terminal::Refused { .. }
        ) {
            tokio::time::sleep(Duration::from_millis(50)).await;
        }
    })
    .await
    .expect("retained output follows the original worktree registration");
    std::fs::remove_file(root.join(".git")).unwrap();
    std::fs::remove_dir(root).unwrap();
    std::fs::rename(root.with_extension("original"), root).unwrap();
}

async fn assert_status(
    client: &mut Client,
    workspace: Workspace<'_>,
    session: Uuid,
    expected: ScriptRunStatus,
) {
    let status_call = script(workspace, ScriptAction::Status { session });
    tokio::time::timeout(Duration::from_secs(6), async {
        loop {
            match terminal(client, status_call.clone()).await {
                Terminal::ScriptStatus {
                    session: reply,
                    status,
                } if reply == session => {
                    if status == expected {
                        return;
                    }
                    assert_eq!(status, ScriptRunStatus::Submitted);
                }
                other => panic!("script status: {other:?}"),
            }
            tokio::time::sleep(Duration::from_millis(25)).await;
        }
    })
    .await
    .expect("script recorded its result");
}

#[tokio::test]
async fn th68_script_receipts_distinguish_close_and_revocation() {
    let kit = interactive_kit();
    let mut client = kit.client().await;
    watch(&mut client).await;
    let project = kit.path("work");
    let (thread, root) = start(&mut client, &project, true).await;
    let (other_thread, other_root) = start(&mut client, &project, true).await;
    let workspace = (thread, root.as_path());
    let saved = save_running_script(&mut client, workspace).await;
    let closed = prepare_and_run(&mut client, workspace, &saved).await;
    wait_script_started(&mut client, thread, closed).await;
    let foreign = script(
        (other_thread, &other_root),
        ScriptAction::Status { session: closed },
    );
    assert!(matches!(
        terminal(&mut client, foreign).await,
        Terminal::Refused { .. }
    ));
    assert_eq!(
        terminal(&mut client, named(thread, closed, SessionAction::Close)).await,
        Terminal::Ready
    );
    assert_status(&mut client, workspace, closed, ScriptRunStatus::Closed).await;

    let revoked = prepare_and_run(&mut client, workspace, &saved).await;
    wait_script_started(&mut client, thread, revoked).await;
    substitute_folder(&root);
    assert_status(&mut client, workspace, revoked, ScriptRunStatus::Revoked).await;
    assert_status(&mut client, workspace, closed, ScriptRunStatus::Closed).await;
}

#[tokio::test]
async fn th68_runner_restart_keeps_an_unfinished_script_unconfirmed() {
    let mut kit = interactive_kit();
    let mut client = kit.client().await;
    watch(&mut client).await;
    let (thread, root) = start(&mut client, &kit.path("work"), true).await;
    let workspace = (thread, root.as_path());
    let saved = save_running_script(&mut client, workspace).await;
    let session = prepare_and_run(&mut client, workspace, &saved).await;
    wait_script_started(&mut client, thread, session).await;

    drop(client);
    kit.end_runner();
    kit.start();
    let mut client = kit.client().await;
    watch(&mut client).await;
    assert_status(
        &mut client,
        workspace,
        session,
        ScriptRunStatus::Unconfirmed,
    )
    .await;
}

async fn save_running_script(client: &mut Client, workspace: Workspace<'_>) -> Script {
    let draft = ScriptDraft {
        id: Uuid::from_u128(27),
        name: "Wait for stop".into(),
        command: "printf 'STARTED\\n'; sleep 600".into(),
    };
    let save = script(
        workspace,
        ScriptAction::Save {
            draft,
            previous: None,
        },
    );
    let Terminal::ProjectScripts { scripts, .. } = terminal(client, save).await else {
        panic!("script saved");
    };
    let [saved] = scripts.as_slice() else {
        panic!("one saved script");
    };
    saved.clone()
}

async fn wait_script_started(client: &mut Client, thread: Uuid, session: Uuid) {
    let read = named(thread, session, SessionAction::Read { after: 0 });
    tokio::time::timeout(Duration::from_secs(4), async {
        loop {
            let Terminal::Chunk { bytes, ended, .. } = terminal(client, read.clone()).await else {
                panic!("script output unavailable");
            };
            assert!(!ended, "script stopped before observation");
            if String::from_utf8_lossy(&bytes).contains("STARTED") {
                return;
            }
            tokio::time::sleep(Duration::from_millis(25)).await;
        }
    })
    .await
    .expect("script announced its start");
}
