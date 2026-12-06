//! A review round travels as one real queued provider input.

use std::path::Path;
use std::time::Duration;

use agent_threads::control::{Action, Outcome};
use agent_threads::git::Scope;
use agent_threads::git::workspace::{
    NewComment, Outcome as Read, ReviewAction, ReviewRequest, ReviewSend, RoundState, Side,
    ViewScope,
};
use serde_json::Value;
use uuid::Uuid;

use super::{CLAUDE_TURNS, Client, Kit, changes, finish_checkpoint, one_commit, start, turns_of};

fn claude() -> String {
    let replay = r#"
        if ($line =~ /Review comments/ && $line =~ /"uuid":"([^"]+)"/) {
            my $receipt = $1;
            my $base = $0;
            $base =~ s{[/][^/]+$}{};
            ++$rounds;
            open(my $sent, '>>', "$base/review-inputs") or die $!;
            print $sent $line;
            close($sent);
            select(undef, undef, undef, 0.01) until -f "$base/echo-$rounds";
            print qq({"type":"user","isReplay":true,"uuid":"$receipt"}\n);
        }
"#;
    CLAUDE_TURNS
        .replace("my $sid = ", "my $rounds = 0;\nmy $sid = ")
        .replace("    if ($line =~", &format!("{replay}    if ($line =~"))
}

async fn action(client: &mut Client, thread: Uuid, review: ReviewAction) -> Outcome {
    let call = client
        .call(Action::WorkspaceReview(ReviewRequest {
            thread,
            repository: None,
            review,
        }))
        .await;
    client.done(call).await
}

fn send_review(id: Uuid, message: &str, notes: Vec<Uuid>) -> ReviewAction {
    ReviewAction::Send(ReviewSend {
        id,
        scope: ViewScope::Thread,
        message: message.into(),
        notes,
    })
}

async fn review_fixture(kit: &Kit) -> (Client, Uuid) {
    let project = kit.path("work");
    one_commit(&project);
    let mut client = kit.client().await;
    let watch = client.call(Action::Watch).await;
    client.done(watch).await;
    let (thread, folder) = start(&mut client, &project, true).await;
    assert_eq!(turns_of(&mut client, thread).await, [0, 1]);
    std::fs::write(folder.join("a"), "reviewed line\n").expect("fixture patch");
    finish_checkpoint(&mut client, thread, 2).await;
    (client, thread)
}

async fn draft(client: &mut Client, thread: Uuid, side: Side, text: &str) -> NewComment {
    let Read::Ready {
        changes,
        viewed,
        commentable: true,
        ..
    } = changes(client, thread, Scope::Thread).await
    else {
        panic!("complete diff with comment proofs");
    };
    let first = viewed.first().expect("file proof");
    NewComment {
        id: Uuid::now_v7(),
        scope: ViewScope::Thread,
        path: first.path.clone(),
        proof: first.proof.clone(),
        patch: changes.files[0].patch.clone().expect("complete patch"),
        side,
        line: 1,
        text: text.into(),
    }
}

fn record(kit: &Kit) -> Value {
    let text = std::fs::read(kit.threads().join("threads.json")).expect("record");
    serde_json::from_slice(&text).expect("record JSON")
}

async fn wait_for(path: &Path) {
    tokio::time::timeout(Duration::from_secs(3), async {
        while !path.is_file() {
            tokio::time::sleep(Duration::from_millis(15)).await;
        }
    })
    .await
    .expect("provider received its input");
}

async fn stage_opposite_sides(client: &mut Client, thread: Uuid) -> Vec<Uuid> {
    let new = draft(client, thread, Side::New, "Keep the new behavior.").await;
    let new_id = new.id;
    let mut wrong = new.clone();
    wrong.patch.push_str("tampered");
    assert!(matches!(
        action(client, thread, ReviewAction::Add(wrong)).await,
        Outcome::Refused { .. }
    ));
    assert_eq!(
        action(client, thread, ReviewAction::Add(new)).await,
        Outcome::Ok
    );
    let old = draft(client, thread, Side::Old, "Remove the old behavior.").await;
    let old_id = old.id;
    assert_eq!(
        action(client, thread, ReviewAction::Add(old)).await,
        Outcome::Ok
    );
    vec![new_id, old_id]
}

async fn queue_first_round(kit: &Kit, client: &mut Client, thread: Uuid) {
    let notes = stage_opposite_sides(client, thread).await;
    let id = Uuid::now_v7();
    let send = send_review(id, "One composed review", notes);
    assert_eq!(action(client, thread, send.clone()).await, Outcome::Ok);
    let saved = record(kit);
    assert_eq!(
        saved["threads"][0]["review"]["rounds"][0]["state"],
        "queued"
    );
    assert_eq!(
        saved["threads"][0]["prepared_queue"][0]["id"],
        id.to_string()
    );
    assert_eq!(action(client, thread, send).await, Outcome::Ok);

    confirm_first_receipt(kit).await;
}

async fn confirm_first_receipt(kit: &Kit) {
    let inputs = kit.path("bin/review-inputs");
    wait_for(&inputs).await;
    let payload = std::fs::read_to_string(inputs).expect("provider input");
    assert_eq!(payload.lines().count(), 1);
    for words in [
        "One composed review",
        "new line 1",
        "old line 1",
        "Keep the new behavior.",
        "Remove the old behavior.",
        "reviewed line",
    ] {
        assert!(payload.contains(words), "provider input has {words}");
    }
    std::fs::write(kit.path("bin/echo-1"), "").expect("release exact provider receipt");
    tokio::time::timeout(Duration::from_secs(4), async {
        loop {
            let saved = record(kit);
            if saved["threads"][0]["review"]["rounds"][0]["state"] == "received" {
                assert!(saved["threads"][0]["prepared_queue"].is_null());
                break;
            }
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
    })
    .await
    .expect("one record holds settled review and cleared queue receipt");
}

#[tokio::test]
async fn th43_composed_review_changes_round_state_only_on_provider_receipt() {
    let mut kit = Kit::with(&claude());
    let (mut client, thread) = review_fixture(&kit).await;
    queue_first_round(&kit, &mut client, thread).await;

    let next = draft(&mut client, thread, Side::New, "A second round.").await;
    let note = next.id;
    assert_eq!(
        action(&mut client, thread, ReviewAction::Add(next)).await,
        Outcome::Ok
    );
    let id = Uuid::now_v7();
    let send = send_review(id, "Unacknowledged review", vec![note]);
    assert_eq!(action(&mut client, thread, send.clone()).await, Outcome::Ok);
    drop(client);
    kit.end_runner();
    kit.start();
    let mut client = kit.client().await;
    let Read::Ready { comments, .. } = changes(&mut client, thread, Scope::Thread).await else {
        panic!("saved comments");
    };
    assert!(comments.iter().any(|comment| comment.round == Some(2) && comment.state == Some(RoundState::Uncertain)));
    assert_eq!(
        comments
            .iter()
            .filter(
                |comment| comment.round == Some(1) && comment.state == Some(RoundState::Received)
            )
            .count(),
        2
    );
    assert_eq!(action(&mut client, thread, send).await, Outcome::Ok);
    let duplicate = client.call(Action::SendQueued { thread, queued: id }).await;
    assert!(matches!(
        client.done(duplicate).await,
        Outcome::Refused { .. }
    ));
}

#[tokio::test]
async fn th43_review_replay_requires_durable_save_and_same_intent() {
    let kit = Kit::with(&claude());
    let (mut client, thread) = review_fixture(&kit).await;
    let draft = draft(&mut client, thread, Side::New, "Persist this one comment.").await;
    let note = draft.id;
    assert_eq!(
        action(&mut client, thread, ReviewAction::Add(draft)).await,
        Outcome::Ok
    );
    let id = Uuid::now_v7();
    let send = send_review(id, "Original review", vec![note]);
    assert_eq!(action(&mut client, thread, send.clone()).await, Outcome::Ok);
    let inputs = kit.path("bin/review-inputs");
    wait_for(&inputs).await;
    let directory = kit.threads();
    let blocked = directory.join("threads.json.new");
    std::fs::create_dir(&blocked).expect("block a new installation");
    assert!(matches!(
        action(&mut client, thread, send.clone()).await,
        Outcome::Refused { .. }
    ));
    std::fs::remove_dir(blocked).expect("restore installation");
    refuse_changed_replays(&mut client, thread, id, note).await;
    assert_eq!(action(&mut client, thread, send).await, Outcome::Ok);
    let saved = record(&kit);
    assert_eq!(
        saved["threads"][0]["review"]["rounds"]
            .as_array()
            .expect("rounds")
            .len(),
        1
    );
    assert_eq!(
        saved["threads"][0]["prepared_queue"][0]["id"],
        id.to_string()
    );
    assert_eq!(
        std::fs::read_to_string(inputs)
            .expect("one provider input")
            .lines()
            .count(),
        1
    );
}

async fn refuse_changed_replays(client: &mut Client, thread: Uuid, id: Uuid, note: Uuid) {
    for changed in [
        send_review(id, "Different summary", vec![note]),
        send_review(id, "Original review", vec![Uuid::now_v7()]),
        ReviewAction::Send(ReviewSend {
            id,
            scope: ViewScope::Turn { turn: 2 },
            message: "Original review".into(),
            notes: vec![note],
        }),
    ] {
        assert!(matches!(
            action(client, thread, changed).await,
            Outcome::Refused { .. }
        ));
    }
}
