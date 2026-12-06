use super::{
    Client, Script, ScriptAction, ScriptDraft, ScriptRunStatus, SessionAction, Terminal, Uuid,
    Workspace, interactive_kit, named, prepare_and_run, script, start, substitute_folder, terminal,
    watch,
};
use std::time::Duration;

pub(super) async fn assert_status(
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
