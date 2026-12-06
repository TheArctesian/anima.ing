use std::path::Path;
use std::time::Duration;

use agent_threads::control::terminal::scripts::{Script, ScriptAction, ScriptDraft};

use super::{
    SessionAction, Term, Terminal, Uuid, interactive_kit, named, start, substitute_folder,
    terminal, watch,
};

fn script(thread: Uuid, worktree: &Path, action: ScriptAction) -> Term {
    Term::ProjectScripts {
        thread,
        worktree: worktree.to_owned(),
        action,
    }
}

#[tokio::test]
async fn th68_script_launch_requires_the_current_project_recipe_and_worktree_and_keeps_fast_output()
{
    let mut kit = interactive_kit();
    let mut client = kit.client().await;
    watch(&mut client).await;
    let project = kit.path("work");
    let (thread, root) = start(&mut client, &project, true).await;
    let (other, other_root) = start(&mut client, &project, true).await;
    let id = Uuid::from_u128(11);
    let draft = ScriptDraft {
        id,
        name: "Show workspace".into(),
        command: concat!(
            "printf 'SCRIPT=%s X=%s\\n' \"$PWD\" \"${ANIMA_TEST_SECRET-unset}\"\n",
            "printf 'launch\\n' >> runs\n",
            "(trap '' HUP; sleep 1; touch escaped) &\n",
        )
        .into(),
    };
    let save = script(
        thread,
        &root,
        ScriptAction::Save {
            draft: draft.clone(),
            previous: None,
        },
    );
    let Terminal::ProjectScripts {
        scripts, worktree, ..
    } = terminal(&mut client, save).await
    else {
        panic!("script saved");
    };
    assert_eq!(worktree, root);
    let [Script { revision, .. }] = scripts.as_slice() else {
        panic!("one saved script");
    };

    let wrong_root = script(thread, &other_root, ScriptAction::List);
    assert!(matches!(
        terminal(&mut client, wrong_root).await,
        Terminal::Refused { .. }
    ));
    let from_same_project = script(other, &other_root, ScriptAction::List);
    assert!(matches!(
        terminal(&mut client, from_same_project).await,
        Terminal::ProjectScripts { scripts: shared, .. } if shared == scripts
    ));

    let prepared = script(
        thread,
        &root,
        ScriptAction::Prepare {
            id,
            revision: *revision,
        },
    );
    let Terminal::ScriptPrepared { session } = terminal(&mut client, prepared).await else {
        panic!("script launch prepared");
    };
    let run = |revision, permit| {
        script(
            thread,
            &root,
            ScriptAction::Run {
                id,
                revision,
                session: permit,
                rows: 24,
                cols: 80,
            },
        )
    };
    assert!(matches!(
        terminal(&mut client, run(Uuid::from_u128(13), session)).await,
        Terminal::Refused { .. }
    ));
    assert!(matches!(
        terminal(&mut client, run(*revision, Uuid::from_u128(12))).await,
        Terminal::Refused { .. }
    ));
    assert_eq!(
        terminal(&mut client, run(*revision, session)).await,
        Terminal::Ready
    );
    let attach = SessionAction::Attach { rows: 24, cols: 80 };
    let wrong_attach = named(other, session, attach.clone());
    assert!(matches!(
        terminal(&mut client, wrong_attach).await,
        Terminal::Refused { .. }
    ));

    let read = named(thread, session, SessionAction::Read { after: 0 });
    let output = tokio::time::timeout(Duration::from_secs(4), async {
        loop {
            match terminal(&mut client, read.clone()).await {
                Terminal::Chunk {
                    bytes, ended: true, ..
                } => break bytes,
                Terminal::Chunk { .. } => tokio::time::sleep(Duration::from_millis(25)).await,
                other => panic!("script output: {other:?}"),
            }
        }
    })
    .await
    .expect("the short command finished");
    assert_eq!(
        terminal(&mut client, named(thread, session, attach)).await,
        Terminal::Ready
    );
    assert!(
        String::from_utf8_lossy(&output).contains(&format!("SCRIPT={} X=unset", root.display()))
    );
    assert_eq!(
        terminal(
            &mut client,
            Term::Open {
                thread: other,
                rows: 24,
                cols: 80
            }
        )
        .await,
        Terminal::Ready
    );
    assert!(matches!(
        terminal(&mut client, read.clone()).await,
        Terminal::Chunk { bytes, ended: true, .. } if bytes == output
    ));
    assert!(matches!(
        terminal(&mut client, Term::ListSessionHistory { thread }).await,
        Terminal::SessionHistory { running, completed } if running.is_empty() && completed == [session]
    ));
    substitute_folder(&root);
    tokio::time::timeout(Duration::from_secs(6), async {
        while !matches!(
            terminal(&mut client, read.clone()).await,
            Terminal::Refused { .. }
        ) {
            tokio::time::sleep(Duration::from_millis(50)).await;
        }
    })
    .await
    .expect("retained output follows the original worktree registration");
    std::fs::remove_file(root.join(".git")).unwrap();
    std::fs::remove_dir(&root).unwrap();
    std::fs::rename(root.with_extension("original"), &root).unwrap();
    drop(client);
    kit.end_runner();
    kit.start();
    let mut client = kit.client().await;
    watch(&mut client).await;
    assert!(matches!(
        terminal(&mut client, run(*revision, session)).await,
        Terminal::Refused { words } if words.contains("already submitted")
    ));
    tokio::time::sleep(Duration::from_millis(1200)).await;
    assert_eq!(
        std::fs::read_to_string(root.join("runs")).unwrap(),
        "launch\n"
    );
    assert!(!root.join("escaped").exists());
}
