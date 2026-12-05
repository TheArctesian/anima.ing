//! A local PTY stays with the registered workspace and is independent of the agent program.

use std::path::Path;
use std::time::Duration;

use agent_threads::control::terminal::{Action as Term, Outcome as Terminal};
use agent_threads::control::{Action, Outcome};
use uuid::Uuid;

use super::{CLAUDE_TURNS, Client, Kit, one_commit, workspace::start};

async fn terminal(client: &mut Client, terminal: Term) -> Terminal {
    let call = client.call(Action::LocalTerminal { terminal }).await;
    let Outcome::LocalTerminal { terminal } = client.done(call).await else {
        panic!("a terminal reply");
    };
    terminal
}

async fn watch(client: &mut Client) {
    let id = client.call(Action::Watch).await;
    client.done(id).await;
}

#[tokio::test]
async fn th49_the_terminal_runs_in_the_registered_folder_and_reattaches() {
    let mut kit = Kit::unstarted(CLAUDE_TURNS);
    let shell = kit.path("bin/login-shell");
    let source = std::fs::read_to_string(&shell).expect("the synthetic login");
    let source = source.replace("export LOGIN_ONLY=", "export SHELL=/bin/sh LOGIN_ONLY=");
    std::fs::write(shell, source).expect("choose a disposable interactive shell");
    one_commit(&kit.path("work"));
    kit.start();
    let mut client = kit.client().await;
    watch(&mut client).await;

    refuses_plain_folder(&mut client, &kit.path("work")).await;
    let (thread, folder) = start(&mut client, &kit.path("work"), true).await;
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
    read_until(&mut client, thread, &expected).await;
    write(&mut client, thread, b"stty size\n").await;
    read_until(&mut client, thread, "26 86").await;

    assert_eq!(terminal(&mut client, open).await, Terminal::Ready);
    read_until(&mut client, thread, &expected).await;
    assert_eq!(
        terminal(&mut client, Term::Close { thread }).await,
        Terminal::Ready
    );
    assert!(matches!(
        terminal(&mut client, Term::Read { thread, after: 0 }).await,
        Terminal::Refused { .. }
    ));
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

async fn read_until(client: &mut Client, thread: Uuid, expected: &str) {
    let result = tokio::time::timeout(Duration::from_secs(6), async {
        let mut output = Vec::new();
        let mut after = 0;
        loop {
            let Terminal::Chunk {
                bytes, next, ended, ..
            } = terminal(client, Term::Read { thread, after }).await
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
    let moved = original.with_extension("original");
    std::fs::rename(&original, &moved).expect("move the original workspace aside");
    std::fs::create_dir(&original).expect("substitute a directory at its path");
    std::fs::copy(moved.join(".git"), original.join(".git"))
        .expect("copy the nominal Git registration");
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
