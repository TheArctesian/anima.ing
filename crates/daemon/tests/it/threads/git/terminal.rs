//! A local PTY stays with the registered workspace and is independent of the agent program.

use std::path::Path;
use std::time::Duration;

use agent_threads::control::terminal::{Action as Term, Outcome as Terminal, SessionAction};
use agent_threads::control::{Action, Outcome};
use uuid::Uuid;

use super::{CLAUDE_TURNS, Client, Kit, one_commit, workspace::start};

mod repositories;
mod scripts;

pub(super) async fn terminal(client: &mut Client, terminal: Term) -> Terminal {
    let call = client.call(Action::LocalTerminal { terminal }).await;
    let Outcome::LocalTerminal { terminal } = client.done(call).await else {
        panic!("a terminal reply");
    };
    terminal
}

pub(super) async fn watch(client: &mut Client) {
    let id = client.call(Action::Watch).await;
    client.done(id).await;
}

#[tokio::test]
async fn th49_the_terminal_runs_in_the_registered_folder_and_reattaches() {
    let kit = interactive_kit();
    let mut client = kit.client().await;
    watch(&mut client).await;

    refuses_plain_folder(&mut client, &kit.path("work")).await;
    let (thread, folder) = start(&mut client, &kit.path("work"), true).await;
    let read = |after| Term::Read { thread, after };
    let open = Term::Open {
        thread,
        rows: 20,
        cols: 70,
    };
    assert_eq!(terminal(&mut client, open.clone()).await, Terminal::Ready);
    assert_eq!(
        terminal(
            &mut client,
            Term::Resize {
                thread,
                rows: 26,
                cols: 86
            }
        )
        .await,
        Terminal::Ready
    );
    write(
        &mut client,
        thread,
        b"printf 'WORKSPACE=%s X=%s\n' \"$PWD\" \"${ANIMA_TEST_SECRET-unset}\"\n",
    )
    .await;
    let expected = format!("WORKSPACE={} X=unset", folder.display());
    read_until(&mut client, read, &expected).await;
    write(&mut client, thread, b"stty size\n").await;
    read_until(&mut client, read, "26 86").await;

    assert_eq!(terminal(&mut client, open).await, Terminal::Ready);
    read_until(&mut client, read, &expected).await;
    assert_eq!(
        terminal(&mut client, Term::Close { thread }).await,
        Terminal::Ready
    );
    assert!(matches!(
        terminal(&mut client, read(0)).await,
        Terminal::Refused { .. }
    ));
}

pub(super) fn interactive_kit() -> Kit {
    let mut kit = Kit::unstarted(CLAUDE_TURNS);
    choose_test_shell(&kit);
    one_commit(&kit.path("work"));
    kit.start();
    kit
}

fn choose_test_shell(kit: &Kit) {
    let shell = kit.path("bin/login-shell");
    let source = std::fs::read_to_string(&shell).expect("the synthetic login");
    let source = source.replace("export LOGIN_ONLY=", "export SHELL=/bin/sh LOGIN_ONLY=");
    std::fs::write(shell, source).expect("choose a disposable interactive shell");
}

fn named(thread: Uuid, session: Uuid, command: SessionAction) -> Term {
    Term::Session {
        thread,
        session,
        command,
    }
}

#[tokio::test]
async fn th68_named_sessions_keep_input_and_close_scoped_to_the_exact_terminal() {
    let kit = interactive_kit();
    let mut client = kit.client().await;
    watch(&mut client).await;
    let (thread, root) = start(&mut client, &kit.path("work"), true).await;
    let (other, _) = start(&mut client, &kit.path("work"), true).await;
    let (one, two) = (Uuid::from_u128(1), Uuid::from_u128(2));
    let default = Term::Open {
        thread,
        rows: 20,
        cols: 70,
    };
    assert_eq!(terminal(&mut client, default).await, Terminal::Ready);
    let open = SessionAction::Open { rows: 20, cols: 70 };
    for session in [one, two] {
        assert_eq!(
            terminal(&mut client, named(thread, session, open.clone())).await,
            Terminal::Ready
        );
    }
    expect_sessions(&mut client, thread, vec![one, two]).await;
    expect_sessions(&mut client, other, vec![]).await;
    let cross_thread = named(other, one, SessionAction::Close);
    assert!(matches!(
        terminal(&mut client, cross_thread).await,
        Terminal::Refused { .. }
    ));

    let read = |after| named(thread, one, SessionAction::Read { after });
    let first = SessionAction::Write {
        bytes: b"printf 'WORK%s=%s\n' SPACE \"$PWD\"\n".to_vec(),
    };
    assert_eq!(
        terminal(&mut client, named(thread, one, first)).await,
        Terminal::Ready
    );
    let expected = format!("WORKSPACE={}", root.display());
    read_until(&mut client, read, &expected).await;
    assert_eq!(
        terminal(&mut client, named(thread, one, open)).await,
        Terminal::Ready
    );
    read_until(&mut client, read, &expected).await;
    assert_no_output(
        &mut client,
        named(thread, two, SessionAction::Read { after: 0 }),
        &expected,
    )
    .await;

    close_session(&mut client, thread, one).await;
    assert!(matches!(
        terminal(&mut client, read(0)).await,
        Terminal::Refused { .. }
    ));
    expect_sessions(&mut client, thread, vec![two]).await;
    close_session(&mut client, thread, two).await;
    let invalid = named(thread, Uuid::nil(), SessionAction::Close);
    assert!(matches!(
        terminal(&mut client, invalid).await,
        Terminal::Refused { .. }
    ));
    assert_no_output(&mut client, Term::Read { thread, after: 0 }, &expected).await;
}

async fn expect_sessions(client: &mut Client, thread: Uuid, sessions: Vec<Uuid>) {
    assert_eq!(
        terminal(client, Term::ListSessions { thread }).await,
        Terminal::Sessions { sessions }
    );
}

async fn close_session(client: &mut Client, thread: Uuid, session: Uuid) {
    assert_eq!(
        terminal(client, named(thread, session, SessionAction::Close)).await,
        Terminal::Ready
    );
}

async fn assert_no_output(client: &mut Client, read: Term, unexpected: &str) {
    let Terminal::Chunk { bytes, .. } = terminal(client, read).await else {
        panic!("the other terminal stays open");
    };
    assert!(!String::from_utf8_lossy(&bytes).contains(unexpected));
}

async fn refuses_plain_folder(client: &mut Client, work: &Path) {
    let (normal, _) = start(client, work, false).await;
    assert!(matches!(
        terminal(
            client,
            Term::Open {
                thread: normal,
                rows: 20,
                cols: 70
            }
        )
        .await,
        Terminal::Refused { .. }
    ));
}

async fn write(client: &mut Client, thread: Uuid, bytes: &[u8]) {
    let action = Term::Write {
        thread,
        bytes: bytes.to_vec(),
    };
    assert_eq!(terminal(client, action).await, Terminal::Ready);
}

async fn read_until(client: &mut Client, read: impl Fn(u64) -> Term, expected: &str) {
    let result = tokio::time::timeout(Duration::from_secs(6), async {
        let mut output = Vec::new();
        let mut after = 0;
        loop {
            let Terminal::Chunk {
                bytes, next, ended, ..
            } = terminal(client, read(after)).await
            else {
                panic!("terminal remains open");
            };
            output.extend(bytes);
            if String::from_utf8_lossy(&output).contains(expected) {
                return;
            }
            assert!(
                !ended,
                "terminal exited with {:?}",
                String::from_utf8_lossy(&output)
            );
            after = next;
            tokio::time::sleep(Duration::from_millis(40)).await;
        }
    })
    .await;
    assert!(
        result.is_ok(),
        "the interactive shell did not write {expected}"
    );
}

#[tokio::test]
async fn th49_a_replaced_registered_folder_cannot_open_a_shell() {
    let kit = Kit::with(CLAUDE_TURNS);
    one_commit(&kit.path("work"));
    let mut client = kit.client().await;
    watch(&mut client).await;
    let (thread, original) = start(&mut client, &kit.path("work"), true).await;
    substitute_folder(&original);
    let result = terminal(
        &mut client,
        Term::Open {
            thread,
            rows: 24,
            cols: 80,
        },
    )
    .await;
    assert!(matches!(result, Terminal::Refused { .. }), "{result:?}");
}

#[tokio::test]
async fn th68_a_named_terminal_is_revoked_when_its_registered_folder_changes() {
    let kit = interactive_kit();
    let mut client = kit.client().await;
    watch(&mut client).await;
    let (thread, root) = start(&mut client, &kit.path("work"), true).await;
    let session = Uuid::from_u128(1);
    let open = SessionAction::Open { rows: 20, cols: 70 };
    assert_eq!(
        terminal(&mut client, named(thread, session, open.clone())).await,
        Terminal::Ready
    );
    expect_sessions(&mut client, thread, vec![session]).await;
    let ready = SessionAction::Write {
        bytes: b"printf '%s_READY\n' SHELL\n".to_vec(),
    };
    assert_eq!(
        terminal(&mut client, named(thread, session, ready)).await,
        Terminal::Ready
    );
    read_until(
        &mut client,
        |after| named(thread, session, SessionAction::Read { after }),
        "SHELL_READY",
    )
    .await;
    substitute_folder(&root);

    tokio::time::timeout(Duration::from_secs(6), async {
        while terminal(&mut client, Term::ListSessions { thread }).await
            == (Terminal::Sessions {
                sessions: vec![session],
            })
        {
            tokio::time::sleep(Duration::from_millis(40)).await;
        }
    })
    .await
    .expect("the named terminal notices the new folder");

    expect_sessions(&mut client, thread, vec![]).await;
    for command in [SessionAction::Read { after: 0 }, open] {
        let result = terminal(&mut client, named(thread, session, command)).await;
        assert!(matches!(result, Terminal::Refused { .. }), "{result:?}");
    }
}

fn substitute_folder(original: &Path) {
    let moved = original.with_extension("original");
    std::fs::rename(original, &moved).expect("move the original workspace aside");
    std::fs::create_dir(original).expect("substitute a directory at its path");
    std::fs::copy(moved.join(".git"), original.join(".git"))
        .expect("copy the nominal Git registration");
}

#[test]
fn th49_the_child_refuses_a_substituted_worktree_inode() {
    let workspace = tempfile::tempdir().expect("workspace");
    let executable = Path::new(env!("CARGO_BIN_EXE_anima-daemon"));
    let checked = std::process::Command::new(executable)
        .arg("local-terminal-helper")
        .arg(workspace.path())
        .args(["0", "0", "/dev/null", "24", "80"])
        .status()
        .expect("run helper");
    assert!(!checked.success());
}
