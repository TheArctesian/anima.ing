use std::path::PathBuf;
use std::time::Duration;

use super::*;

#[tokio::test]
async fn thr_196_only_the_person_receives_waiting_prompt_text() {
    use agent_threads::control::{Change, Outcome, ThreadRow, Update};
    use uuid::Uuid;

    let row: ThreadRow = serde_json::from_value(serde_json::json!({
        "id": Uuid::nil(), "program": "claude_code", "folder": "/fixture",
        "mode": "full_access", "state": "stopped", "title": "Fixture",
        "started": "2026-01-01T00:00:00Z", "open": [],
        "queued": [{ "id": Uuid::from_u128(1), "text": "private fixture", "maybe_sent": true }],
    }))
    .expect("a retained queue in a stopped row");
    let update = Update {
        thread: row.id,
        seq: 1,
        change: Change::State {
            state: row.state,
            row: Box::new(row.clone()),
        },
    };
    let replies = [
        Reply::Done {
            id: 1,
            result: Outcome::Threads {
                threads: vec![row],
                holder: None,
            },
        },
        Reply::Update(Box::new(update.clone())),
        Reply::Done {
            id: 2,
            result: Outcome::Earlier {
                updates: vec![update],
            },
        },
    ];

    check_waiting_prompt_visibility(Authority::Local, &replies, true).await;
    check_waiting_prompt_visibility(Authority::WorkspaceAgent, &replies, false).await;
}

async fn check_waiting_prompt_visibility(authority: Authority, replies: &[Reply], visible: bool) {
    let (client, server) = UnixStream::pair().expect("a synthetic connection");
    let (read, mut write) = client.into_split();
    let mut frames = BufReader::new(read).lines();
    let (send, mut calls) = mpsc::channel(1);
    let serving = tokio::spawn(serve(server, send, PathBuf::from("/fixture"), authority));
    write
        .write_all(b"{\"id\":1,\"call\":\"list\"}\n")
        .await
        .expect("send");
    let incoming = tokio::time::timeout(Duration::from_secs(8), calls.recv())
        .await
        .expect("runner accepted the connection")
        .expect("list call");
    for reply in replies {
        assert!(tell(&incoming.client, reply));
        let frame = tokio::time::timeout(Duration::from_secs(8), frames.next_line())
            .await
            .expect("reply deadline")
            .expect("read reply")
            .expect("reply");
        assert_eq!(
            frame.contains("private fixture"),
            visible,
            "queue visibility for the peer"
        );
        assert!(
            frame.contains("Fixture"),
            "other thread metadata stays visible"
        );
    }
    drop(write);
    drop(incoming);
    serving.await.expect("the connection ended");
}
