use agent_threads::control::{Action, Change, Outcome};
use agent_threads::drive::{DriveEvent, TurnOutcome};
use agent_threads::git::Scope;
use agent_threads::git::workspace::{Outcome as Read, Refusal, Request};
use uuid::Uuid;

use super::{
    CLAUDE_TURNS, Client, Kit, finish_checkpoint, one_commit, read_changes, start, turns_of,
};

#[tokio::test]
async fn review_resolves_the_runner_completion_and_keeps_that_checkpoint_after_restart() {
    let mut kit = Kit::with(CLAUDE_TURNS);
    let checkout = kit.path("work");
    one_commit(&checkout);
    let mut client = kit.client().await;
    let watch = client.call(Action::Watch).await;
    client.done(watch).await;
    let (thread, folder) = start(&mut client, &checkout, true).await;
    assert_eq!(turns_of(&mut client, thread).await, [0, 1]);
    std::fs::write(folder.join("a"), "selected checkpoint\n").expect("edit worktree");
    finish_checkpoint(&mut client, thread, 2).await;
    let ending = latest_completion(&mut client, thread).await;

    std::fs::write(folder.join("a"), "a later checkpoint\n").expect("edit worktree again");
    finish_checkpoint(&mut client, thread, 3).await;
    drop(client);
    kit.end_runner();
    kit.start();
    let mut client = kit.client().await;
    let exact = Request {
        thread,
        scope: Scope::Thread,
        turn_end: Some(ending),
    };
    let Read::Ready {
        changes,
        checkpoint: Some(checkpoint),
        viewed,
        ..
    } = read_changes(&mut client, exact).await
    else {
        panic!("read the exact checkpoint after restarting the runner");
    };
    assert_eq!((checkpoint.turn, checkpoint.turn_end), (2, Some(ending)));
    assert_eq!(viewed[0].path, "a");
    let patch = changes.files[0]
        .patch
        .as_deref()
        .expect("the textual checkpoint");
    assert!(patch.contains("+selected checkpoint"), "{patch}");
    assert!(!patch.contains("a later checkpoint"), "{patch}");
    assert_eq!(
        read_changes(
            &mut client,
            Request {
                turn_end: Some(u64::MAX),
                ..exact
            }
        )
        .await,
        Read::Refused {
            why: Refusal::UnknownCheckpoint
        }
    );
}

async fn latest_completion(client: &mut Client, thread: Uuid) -> u64 {
    let earlier = client
        .call(Action::Earlier {
            thread,
            before: u64::MAX,
            most: 100,
        })
        .await;
    let Outcome::Earlier { updates, .. } = client.done(earlier).await else {
        panic!("read the real runner timeline");
    };
    updates
        .into_iter()
        .rev()
        .find(|update| {
            matches!(
                update.change,
                Change::Said {
                    event: DriveEvent::TurnEnded {
                        outcome: TurnOutcome::Completed,
                        ..
                    }
                }
            )
        })
        .expect("one completion after the edit")
        .seq
}
