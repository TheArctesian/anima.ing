//! The CLI against a private thread-runner socket with a lost reply.

use std::cell::Cell;
use std::fs;
use std::os::unix::fs::PermissionsExt as _;
use std::time::Duration;

use agent_threads::control::{Action, Call, Outcome, Reply, SOCKET};
use tokio::io::{AsyncBufReadExt as _, AsyncWriteExt as _, BufReader};
use tokio::net::UnixListener;

use crate::kit::Anima;

const THREAD: &str = "c30b92dd-5d0d-40e2-978e-3f26d0cf9af1";
const PROMPT: &str = "A synthetic follow-up.";

#[tokio::test]
async fn a_lost_runner_reply_leaves_send_delivery_unknown() {
    let root = tempfile::tempdir_in("/tmp").expect("short temporary daemon home");
    let threads = root.path().join("threads");
    fs::create_dir(&threads).expect("threads folder");
    let socket = threads.join(SOCKET);
    let listener = UnixListener::bind(&socket).expect("listen on the runner socket");
    fs::set_permissions(&socket, fs::Permissions::from_mode(0o600)).expect("private socket");
    let anima = Anima::new().with(
        "ANIMA_DAEMON_HOME",
        root.path().to_str().expect("UTF-8 daemon home"),
    );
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
                    let reply = Reply::Done {
                        id: call.id,
                        result: Outcome::Version {
                            version: env!("CARGO_PKG_VERSION").to_owned(),
                            workspace_changes: false,
                        },
                    };
                    let mut frame = serde_json::to_vec(&reply).expect("write version reply");
                    frame.push(b'\n');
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
