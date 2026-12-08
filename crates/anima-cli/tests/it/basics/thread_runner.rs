//! The CLI against a private thread-runner socket with a lost reply.

use std::cell::Cell;
use std::fs;
use std::os::unix::fs::PermissionsExt as _;
use std::time::Duration;

use agent_threads::control::{Action, Call, Outcome, Reply, SOCKET};
use tokio::io::{AsyncBufReadExt as _, AsyncWriteExt as _, BufReader};
use tokio::net::UnixListener;

use crate::kit::Anima;

mod models;

const THREAD: &str = "c30b92dd-5d0d-40e2-978e-3f26d0cf9af1";
const PROMPT: &str = "A synthetic follow-up.";

#[tokio::test]
async fn a_lost_runner_reply_leaves_send_delivery_unknown() {
    let (_root, listener, anima) = local_runner();
    let sends = Cell::new(0);
    let runner = async {
        loop {
            let (stream, _) = listener.accept().await.expect("CLI connects");
            let (read, mut write) = stream.into_split();
            let line = BufReader::new(read)
                .lines()
                .next_line()
                .await
                .expect("read")
                .expect("call");
            let call: Call = serde_json::from_str(&line).expect("a runner call");
            match call.action {
                Action::Send { thread, text, .. } => {
                    assert_eq!(thread.to_string(), THREAD);
                    assert_eq!(text, PROMPT);
                    sends.set(sends.get() + 1);
                }
                // Older clients may check the live daemon's version after losing the reply.
                Action::Version => {
                    let frame = version_frame(call.id);
                    write.write_all(&frame).await.expect("send version reply");
                }
                other => panic!("unexpected runner call: {other:?}"),
            }
        }
    };
    let outcome = tokio::time::timeout(Duration::from_secs(10), async {
        tokio::select! {
            outcome = anima.run(&["agents", "send", THREAD, PROMPT]) => outcome,
            () = runner => unreachable!("runner listens until the CLI ends"),
        }
    })
    .await
    .expect("CLI exits after losing the reply");
    assert_eq!(sends.get(), 1, "the CLI submitted the send only once");
    assert_ne!(outcome.code, 0, "{outcome:?}");
    assert!(
        outcome
            .stderr
            .contains("may already have reached the runner"),
        "{outcome:?}"
    );
}

/// The newline-ended reply of a runner without workspace changes or workflow runs.
fn version_frame(id: u64) -> Vec<u8> {
    let reply = Reply::Done {
        id,
        result: Outcome::Version {
            version: env!("CARGO_PKG_VERSION").to_owned(),
            workspace_changes: false,
            workflow_runs: false,
        },
    };
    let mut frame = serde_json::to_vec(&reply).expect("write version reply");
    frame.push(b'\n');
    frame
}

#[tokio::test]
async fn a_named_skill_uses_this_threads_catalog_and_refuses_an_ambiguous_name() {
    for ambiguous in [false, true] {
        let (_root, listener, anima) = local_runner();
        let command = anima.run(&["code", "send", THREAD, PROMPT, "--skill", "review"]);
        let (output, ()) = tokio::time::timeout(Duration::from_secs(10), async {
            tokio::join!(command, serve_named_skill(listener, ambiguous))
        })
        .await
        .expect("CLI uses its catalog and exits");
        if ambiguous {
            assert_ne!(output.code, 0, "{output:?}");
            assert!(
                output.stderr.contains("more than one eligible skill"),
                "{output:?}"
            );
        } else {
            assert_eq!(output.code, 0, "{output:?}");
        }
    }
}

async fn serve_named_skill(listener: UnixListener, ambiguous: bool) {
    use agent_threads::drive::{ChosenSkill, CommandLists, SkillRow};

    const PATH: &str = "/workspace/.agents/skills/review/SKILL.md";
    let (stream, _) = listener.accept().await.expect("CLI connects");
    let (read, mut write) = stream.into_split();
    let mut lines = BufReader::new(read).lines();
    let request = runner_call(
        &lines
            .next_line()
            .await
            .expect("read")
            .expect("catalog call"),
    );
    assert!(
        matches!(request.action, Action::Commands { thread: Some(id), program: None, folder: None } if id.to_string() == THREAD)
    );
    let row = |path: &str| SkillRow {
        name: "review".into(),
        description: None,
        short: None,
        scope: "repo".into(),
        path: path.into(),
        user_only: true,
    };
    let mut skills = vec![row(PATH)];
    if ambiguous {
        skills.push(row("/workspace/other/review/SKILL.md"));
    }
    runner_reply(
        &mut write,
        request.id,
        Outcome::Commands {
            lists: CommandLists {
                commands: vec![],
                skills,
            },
            pending: false,
        },
    )
    .await;
    let following = lines.next_line().await.expect("read send");
    if ambiguous {
        assert!(
            following.is_none(),
            "an ambiguous choice cannot send a prompt"
        );
    } else {
        let send = runner_call(&following.expect("send call"));
        assert!(
            matches!(send.action, Action::Send { thread, text, skills, .. } if thread.to_string() == THREAD && text == PROMPT && skills == [ChosenSkill {name: "review".into(), path: PATH.into()}])
        );
        runner_reply(&mut write, send.id, Outcome::Ok).await;
    }
}

fn runner_call(line: &str) -> Call {
    serde_json::from_str(line).expect("a runner call")
}

async fn runner_reply(write: &mut tokio::net::unix::OwnedWriteHalf, id: u64, result: Outcome) {
    let mut frame = serde_json::to_vec(&Reply::Done { id, result }).expect("encode reply");
    frame.push(b'\n');
    write.write_all(&frame).await.expect("reply to CLI");
}

fn local_runner() -> (tempfile::TempDir, UnixListener, Anima) {
    let root = tempfile::tempdir_in("/tmp").expect("short temporary daemon home");
    let threads = root.path().join("threads");
    fs::create_dir(&threads).expect("threads folder");
    let socket = threads.join(SOCKET);
    let listener = UnixListener::bind(&socket).expect("runner socket");
    fs::set_permissions(&socket, fs::Permissions::from_mode(0o600)).expect("private socket");
    let anima = Anima::new().with("ANIMA_DAEMON_HOME", root.path().to_str().expect("path"));
    (root, listener, anima)
}
