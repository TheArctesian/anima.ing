//! The calls of the queue (TH109) through the socket, as a client writes them: each frame is
//! read and answered. A field of a call that the frame holds too (`id`, `call`) made the runner
//! close the connection before.

use std::os::unix::fs::PermissionsExt as _;

use agent_threads::control::{Action, ListingChange, Outcome, Refusal};
use agent_threads::drive::{Mode, Program};
use serde_json::Value;
use uuid::Uuid;

use super::runner::{CLAUDE, Kit};

#[tokio::test]
async fn th109_each_call_of_the_queue_is_read_and_answered_through_the_socket() {
    let kit = Kit::with(CLAUDE);
    std::fs::create_dir_all(kit.path("work")).expect("a folder");
    let mut client = kit.client().await;
    let thread = start_claude(&kit, &mut client).await;
    // The made Claude Code waits for an answer, so a queued prompt waits too.
    let queue = client
        .call(Action::Queue {
            thread,
            text: "later".to_owned(),
        })
        .await;
    assert_eq!(client.done(queue).await, Outcome::Ok);
    assert_private_queue(&kit, "later");

    let gone = Uuid::now_v7();
    for action in [
        Action::Requeue {
            thread,
            queued: gone,
            text: "new words".to_owned(),
        },
        Action::Unqueue {
            thread,
            queued: gone,
        },
        Action::SendQueued {
            thread,
            queued: gone,
        },
    ] {
        let call = client.call(action.clone()).await;
        assert_eq!(
            client.done(call).await,
            Outcome::Refused {
                why: Refusal::RequestGone
            },
            "{action:?} was read and answered"
        );
    }
}

// Gives the holder time to acknowledge delivery to its input queue before the provider echoes.
const DELAYED_ECHO: &str = r#"#!/usr/bin/perl
$| = 1;
print qq({"type":"system","subtype":"init","session_id":"queue","model":"made"}\n);
while (my $line = <STDIN>) {
    next unless $line =~ /"uuid":"([^"]+)"/;
    my $receipt = $1;
    die "missing replay flag" unless grep { $_ eq "--replay-user-messages" } @ARGV;
    select(undef, undef, undef, 0.01) until -f "allow-echo";
    print qq({"type":"user","isReplay":true,"uuid":"$receipt"}\n);
}
"#;

#[tokio::test]
async fn thr196_the_holders_ack_does_not_remove_the_prompt_before_the_provider_echoes() {
    let kit = Kit::with(DELAYED_ECHO);
    let mut client = kit.client().await;
    let thread = start_claude(&kit, &mut client).await;
    let queue = client
        .call(Action::Queue {
            thread,
            text: "delayed".to_owned(),
        })
        .await;
    assert_eq!(client.done(queue).await, Outcome::Ok);
    let id = record(&kit)["threads"][0]["row"]["queued"][0]["id"]
        .as_str()
        .expect("waiting id")
        .parse()
        .expect("UUID");
    let send = client.call(Action::SendQueued { thread, queued: id }).await;
    assert_eq!(client.done(send).await, Outcome::Ok);
    assert_eq!(
        record(&kit)["threads"][0]["prepared_queue"][0]["text"],
        "delayed"
    );
    std::fs::write(kit.path("work/allow-echo"), "").expect("allow provider replay");
    tokio::time::timeout(std::time::Duration::from_secs(3), async {
        while !record(&kit)["threads"][0]["prepared_queue"].is_null() {
            tokio::time::sleep(std::time::Duration::from_millis(20)).await;
        }
    })
    .await
    .expect("only the provider replay clears the prepared prompt");
}

async fn start_claude(kit: &Kit, client: &mut super::runner::Client) -> Uuid {
    let start = client
        .call(Action::Start {
            provider_address: None,
            program: Program::ClaudeCode,
            folder: kit.path("work"),
            mode: Mode::FullAccess,
            model: None,
            effort: None,
            speed: None,
            prompt: "first".to_owned(),
            program_path: None,
            draft: None,
            attachments: Vec::new(),
            worktree: false,
            base: None,
            profile: None,
        })
        .await;
    let Outcome::Started { thread, .. } = client.done(start).await else {
        panic!("the thread started");
    };
    thread
}

fn assert_private_queue(kit: &Kit, text: &str) {
    let record_path = kit.threads().join("threads.json");
    assert_eq!(record(kit)["threads"][0]["row"]["queued"][0]["text"], text);
    assert_eq!(
        std::fs::metadata(record_path)
            .expect("record mode")
            .permissions()
            .mode()
            & 0o777,
        0o600
    );
}

fn record(kit: &Kit) -> Value {
    let path = kit.threads().join("threads.json");
    serde_json::from_slice(&std::fs::read(path).expect("runner record")).expect("JSON")
}

#[tokio::test]
async fn thr196_removing_a_stopped_queue_reports_failed_persistence_and_allows_retry() {
    let kit = Kit::with(CLAUDE);
    let mut client = kit.client().await;
    let thread = start_claude(&kit, &mut client).await;
    let queue = client
        .call(Action::Queue {
            thread,
            text: "remove with thread".into(),
        })
        .await;
    assert_eq!(client.done(queue).await, Outcome::Ok);
    super::listing::stopped(&mut client, thread).await;

    let blocked = kit.threads().join("threads.json.new");
    std::fs::create_dir(&blocked).expect("make atomic installation fail");
    let remove = Action::ChangeListing {
        thread,
        change: ListingChange::Remove,
    };
    let call = client.call(remove.clone()).await;
    let refused = client.done(call).await;
    assert!(matches!(
        refused,
        Outcome::Refused {
            why: Refusal::CannotChange { .. }
        }
    ));
    assert_private_queue(&kit, "remove with thread");

    let list = client.call(Action::List).await;
    let Outcome::Threads { threads, .. } = client.done(list).await else {
        panic!("read the runner jobs");
    };
    assert!(
        threads
            .iter()
            .any(|row| row.id == thread && row.queued.len() == 1)
    );

    std::fs::remove_dir(blocked).expect("allow atomic installation");
    let call = client.call(remove).await;
    assert!(matches!(client.done(call).await, Outcome::Listings { .. }));
    assert_eq!(
        record(&kit)["threads"]
            .as_array()
            .expect("saved rows")
            .len(),
        0
    );
}
