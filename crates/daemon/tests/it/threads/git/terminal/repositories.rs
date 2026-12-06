use agent_threads::control::terminal::RepositoryAction;

use super::{
    SessionAction, Term, Terminal, Uuid, interactive_kit, named, one_commit, read_until, start,
    terminal, watch,
};

fn scope(thread: Uuid, repository: &str, terminal: RepositoryAction) -> Term {
    Term::Repository {
        thread,
        repository: repository.to_owned(),
        terminal,
    }
}

async fn refused(client: &mut super::Client, request: Term) {
    assert!(matches!(
        terminal(client, request).await,
        Terminal::Refused { .. }
    ));
}

#[tokio::test]
async fn the_exact_registered_repository_owns_a_named_terminal_and_its_output() {
    let kit = interactive_kit();
    let docs = kit.path("documentation");
    std::fs::create_dir(&docs).expect("another project");
    one_commit(&docs);
    let mut client = kit.client().await;
    watch(&mut client).await;
    let (thread, folder) = start(&mut client, &kit.path("work"), true).await;
    let (other, _) = start(&mut client, &docs, true).await;
    let session = Uuid::now_v7();
    let command = |thread, repository, command| {
        scope(
            thread,
            repository,
            RepositoryAction::Session { session, command },
        )
    };
    let open = SessionAction::Open { rows: 24, cols: 80 };
    refused(&mut client, command(thread, "documentation", open.clone())).await;
    assert_eq!(
        terminal(&mut client, command(thread, "work", open)).await,
        Terminal::Ready
    );
    assert_eq!(
        terminal(
            &mut client,
            scope(thread, "work", RepositoryAction::ListSessions)
        )
        .await,
        Terminal::Sessions {
            sessions: vec![session]
        }
    );
    let close = command(thread, "documentation", SessionAction::Close);
    refused(&mut client, close).await;
    let wrong_thread = command(other, "documentation", SessionAction::Read { after: 0 });
    refused(&mut client, wrong_thread).await;
    let print = SessionAction::Write {
        bytes: b"printf 'WORKTREE=%s\\n' \"$PWD\"\n".to_vec(),
    };
    assert_eq!(
        terminal(&mut client, command(thread, "work", print)).await,
        Terminal::Ready
    );
    let expected = format!("WORKTREE={}", folder.display());
    read_until(
        &mut client,
        |after| command(thread, "work", SessionAction::Read { after }),
        &expected,
    )
    .await;
    assert_eq!(
        terminal(&mut client, command(thread, "work", SessionAction::Close)).await,
        Terminal::Ready
    );
}

#[tokio::test]
async fn a_multi_repo_thread_can_open_the_selected_sibling_without_rebinding_its_primary_terminal()
{
    use super::super::workspace_set::{CODEX, start_registered};
    use super::{CLAUDE_TURNS, Kit, choose_test_shell};

    let mut kit = Kit::unstarted(CLAUDE_TURNS);
    choose_test_shell(&kit);
    std::fs::write(kit.path("bin/codex"), CODEX).expect("fixture provider");
    let (primary, docs) = (kit.path("work"), kit.path("documentation"));
    std::fs::create_dir(&docs).expect("second project");
    one_commit(&primary);
    one_commit(&docs);
    kit.start();
    let mut client = kit.client().await;
    let (thread, root) = start_registered(&mut client, &primary, &docs).await;
    let session = Uuid::now_v7();
    let command =
        |name, command| scope(thread, name, RepositoryAction::Session { session, command });
    let open = SessionAction::Open { rows: 24, cols: 80 };
    assert_eq!(
        terminal(&mut client, command("documentation", open.clone())).await,
        Terminal::Ready
    );
    assert!(matches!(
        terminal(&mut client, named(thread, session, open)).await,
        Terminal::Refused { .. }
    ));
    let print = SessionAction::Write {
        bytes: b"printf 'ROOT=%s\\n' \"$PWD\"\n".to_vec(),
    };
    assert_eq!(
        terminal(&mut client, command("documentation", print)).await,
        Terminal::Ready
    );
    let expected = format!("ROOT={}", root.with_file_name("documentation").display());
    read_until(
        &mut client,
        |after| command("documentation", SessionAction::Read { after }),
        &expected,
    )
    .await;
    assert_eq!(
        terminal(&mut client, command("documentation", SessionAction::Close)).await,
        Terminal::Ready
    );
}

#[tokio::test]
async fn primary_receipts_and_explicit_repository_sessions_stay_separate_at_the_same_root() {
    let kit = interactive_kit();
    let mut client = kit.client().await;
    watch(&mut client).await;
    let (thread, _) = start(&mut client, &kit.path("work"), true).await;
    let primary = Uuid::now_v7();
    let repository = Uuid::now_v7();
    let open = SessionAction::Open { rows: 24, cols: 80 };
    let specific = |session, command| {
        scope(
            thread,
            "work",
            RepositoryAction::Session { session, command },
        )
    };
    assert_eq!(
        terminal(&mut client, named(thread, primary, open.clone())).await,
        Terminal::Ready
    );
    assert_eq!(
        terminal(&mut client, specific(repository, open.clone())).await,
        Terminal::Ready
    );
    refused(&mut client, specific(primary, open.clone())).await;
    refused(&mut client, named(thread, repository, open)).await;
    refused(
        &mut client,
        specific(primary, SessionAction::Read { after: 0 }),
    )
    .await;
    refused(&mut client, named(thread, repository, SessionAction::Close)).await;
    assert_eq!(
        terminal(&mut client, Term::ListSessionHistory { thread }).await,
        Terminal::SessionHistory {
            running: vec![primary],
            completed: vec![]
        },
    );
    assert_eq!(
        terminal(
            &mut client,
            scope(thread, "work", RepositoryAction::ListSessions)
        )
        .await,
        Terminal::Sessions {
            sessions: vec![repository]
        },
    );
}
