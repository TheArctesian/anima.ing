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

    check_person(&replies).await;
    check_workspace_agent(&replies).await;
}

async fn check_person(replies: &[Reply]) {
    // An unnamed socket pair does not establish person authority on every host. Start
    // with the person role so the fixture exercises the production projection and writer.
    let (client, server) = UnixStream::pair().expect("a person reply socket");
    let (reading, _) = client.into_split();
    let (_, writing) = server.into_split();
    let (caller, queue) = internal_caller();
    let serving = tokio::spawn(write_frames(
        writing,
        queue,
        Arc::clone(&caller.client.waiting),
        Arc::clone(&caller.client.closed),
    ));
    check_waiting_prompt_visibility(
        &caller.client,
        replies,
        true,
        BufReader::new(reading).lines(),
    )
    .await;
    drop(caller);
    serving.await.expect("the person writer ended");
}

async fn check_workspace_agent(replies: &[Reply]) {
    let (client, server) = UnixStream::pair().expect("a workspace agent connection");
    let (read, mut write) = client.into_split();
    let (send, mut calls) = mpsc::channel(1);
    let serving = tokio::spawn(serve(
        server,
        send,
        PathBuf::from("/fixture"),
        Authority::WorkspaceAgent,
    ));
    write
        .write_all(b"{\"id\":1,\"call\":\"list\"}\n")
        .await
        .expect("send");
    let incoming = tokio::time::timeout(Duration::from_secs(8), calls.recv())
        .await
        .expect("runner accepted the connection")
        .expect("list call");
    assert!(incoming.agent, "the workspace socket is an agent");
    check_waiting_prompt_visibility(
        &incoming.client,
        replies,
        false,
        BufReader::new(read).lines(),
    )
    .await;
    drop(write);
    drop(incoming);
    serving.await.expect("the agent connection ended");
}

async fn check_waiting_prompt_visibility(
    client: &Client,
    replies: &[Reply],
    visible: bool,
    mut frames: tokio::io::Lines<BufReader<tokio::net::unix::OwnedReadHalf>>,
) {
    for reply in replies {
        assert!(tell(client, reply));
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
}
