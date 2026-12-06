//! The calls of the queue (TH109) through the socket, as a client writes them: each frame is
//! read and answered. A field of a call that the frame holds too (`id`, `call`) made the runner
//! close the connection before.

use std::os::unix::fs::PermissionsExt as _;
use std::time::Duration;

use agent_threads::control::{Action, Change, ListingChange, Outcome, Refusal};
use agent_threads::drive::{DriveEvent, Mode, Program};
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

// Hold provider evidence across a real runner restart, while this same child stays in the holder.
const DELAYED_ECHO: &str = r#"#!/usr/bin/perl
$| = 1;
print qq({"type":"system","subtype":"init","session_id":"queue","model":"made"}\n);
while (my $line = <STDIN>) {
    next unless $line =~ /"uuid":"([^"]+)"/;
    my $receipt = $1;
    die "missing replay flag" unless grep { $_ eq "--replay-user-messages" } @ARGV;
    open(my $seen, ">>", "provider-inputs"); print $seen "$$\n"; close($seen);
    select(undef, undef, undef, 0.01) until -f "echo-wrong";
    print qq({"type":"user","isReplay":true,"uuid":"wrong","session_id":"queue"}\n);
    print qq({"type":"user","isReplay":true,"uuid":"$receipt","session_id":"wrong"}\n);
    print qq({"type":"assistant","message":{"content":[{"type":"text","text":"wrong receipt sent"}]}}\n);
    select(undef, undef, undef, 0.01) until -f "echo-right";
    print qq({"type":"user","isReplay":true,"uuid":"$receipt","session_id":"queue"}\n) for 1..2;
}
"#;

#[tokio::test]
async fn th64_only_the_same_held_claude_process_can_confirm_delivery_after_restart() {
    let mut kit = Kit::with(DELAYED_ECHO);
    let mut client = kit.client().await;
    let thread = start_claude(&kit, &mut client).await;
    queue(&mut client, thread, "delayed").await;
    queue(&mut client, thread, "waiting").await;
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

    kit.end_runner();
    kit.start();
    let mut client = kit.client().await;
    let watch = client.call(Action::Watch).await;
    assert_eq!(client.done(watch).await, Outcome::Ok);
    let list = client.call(Action::List).await;
    let Outcome::Threads { threads, .. } = client.done(list).await else {
        panic!("runner threads");
    };
    assert_eq!(threads[0].id, thread);
    assert!(threads[0].queue_paused);
    assert!(threads[0].queued[0].maybe_sent);
    assert_eq!(threads[0].queued[0].text, "delayed");

    std::fs::write(kit.path("work/echo-wrong"), "").expect("send mismatched evidence");
    client
        .until(|reply| {
            matches!(super::runner::change(reply), Some(Change::Said {
            event: DriveEvent::Message { text, .. }
        }) if text == "wrong receipt sent")
        })
        .await;
    assert_eq!(
        record(&kit)["threads"][0]["row"]["queued"][0]["text"],
        "delayed"
    );

    std::fs::write(kit.path("work/echo-right"), "").expect("send the exact receipt twice");
    wait_for_confirmed_delivery(&kit).await;
    let consumed = std::fs::read_to_string(kit.path("work/provider-inputs"))
        .expect("the real child logged its input");
    assert_eq!(
        consumed.lines().count(),
        1,
        "no duplicate send across restart"
    );
    let pid = consumed.trim().parse::<u32>().expect("same child PID");
    assert!(anima_daemon::threads::tree::alive(pid));
}

async fn wait_for_confirmed_delivery(kit: &Kit) {
    tokio::time::timeout(Duration::from_secs(5), async {
        loop {
            let saved = record(kit);
            if saved["threads"][0]["row"]["queued"][0]["text"] == "waiting" {
                assert!(saved["threads"][0]["row"]["queued"][1].is_null());
                break;
            }
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
    })
    .await
    .expect("the exact provider replay clears only its uncertain queue entry");
}

async fn queue(client: &mut super::runner::Client, thread: Uuid, text: &str) {
    let queue = client
        .call(Action::Queue {
            thread,
            text: text.to_owned(),
        })
        .await;
    assert_eq!(client.done(queue).await, Outcome::Ok);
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
