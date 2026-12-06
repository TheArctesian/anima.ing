use agent_threads::control::terminal::RepositoryAction;

use super::{
    SessionAction, Term, Terminal, Uuid, interactive_kit, one_commit, read_until, start, terminal,
    watch,
};

fn scope(thread: Uuid, repository: &str, terminal: RepositoryAction) -> Term {
    Term::Repository {
        thread,
        repository: repository.to_owned(),
        terminal,
    }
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
    assert!(matches!(
        terminal(&mut client, command(thread, "documentation", open.clone())).await,
        Terminal::Refused { .. }
    ));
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
    assert!(matches!(
        terminal(&mut client, close).await,
        Terminal::Refused { .. }
    ));
    let wrong_thread = command(other, "documentation", SessionAction::Read { after: 0 });
    assert!(matches!(
        terminal(&mut client, wrong_thread).await,
        Terminal::Refused { .. }
    ));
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
