//! The marks of the shelves of a thread (TH61): kept across a restart, and said to each watch.

use agent_threads::control::{Action, ListingChange, Marks, Outcome, Refusal, Reply, Update};
use uuid::Uuid;

use super::super::attach::CLAUDE_KEEPS;
use super::super::files::started;
use super::super::runner::{CLAUDE, Client, Kit};
use super::{change, listings, stopped};

#[tokio::test]
async fn th61_a_settle_and_a_snooze_are_kept_after_a_restart_and_a_bad_snooze_is_refused() {
    let mut kit = Kit::with(CLAUDE);
    let mut client = kit.client().await;
    let (settled, snoozed) = (Uuid::now_v7(), Uuid::now_v7());
    change(&mut client, settled, ListingChange::Settle { on: true }).await;
    let until = chrono::Utc::now() + chrono::TimeDelta::hours(3);
    change(&mut client, snoozed, ListingChange::Snooze { until }).await;
    let past = chrono::Utc::now() - chrono::TimeDelta::hours(1);
    assert_eq!(
        change(&mut client, snoozed, ListingChange::Snooze { until: past }).await,
        Outcome::Refused {
            why: Refusal::BadValue
        }
    );
    drop(client);

    kit.end_runner();
    kit.start();
    let mut client = kit.client().await;
    let kept = listings(&mut client).await;
    let of = |thread: Uuid| {
        kept.iter()
            .find(|listing| listing.thread == thread)
            .cloned()
    };
    assert!(of(settled).is_some_and(|listing| listing.marks.settled_at.is_some()));
    let snooze = of(snoozed)
        .expect("kept")
        .marks
        .snoozed_until
        .expect("snoozed");
    assert_eq!(snooze.timestamp_micros(), until.timestamp_micros());

    change(&mut client, snoozed, ListingChange::Wake).await;
    let woken = listings(&mut client).await;
    let marks = woken
        .iter()
        .find(|listing| listing.thread == snoozed)
        .expect("the wake is kept")
        .marks;
    assert!(marks.snoozed_until.is_none() && marks.woke_at.is_some());
}

async fn next_update(watcher: &mut Client) -> Update {
    match watcher
        .until(|reply| matches!(reply, Reply::Update(_)))
        .await
    {
        Reply::Update(update) => *update,
        Reply::Done { .. } => unreachable!("only an update is wanted"),
    }
}

/// The daemon publishes a thread when a watch speaks, so a settle that said nothing would reach
/// the other devices late (K8 Section 4.1).
#[tokio::test]
async fn th61_a_watch_hears_a_settle_once() {
    let kit = Kit::with(CLAUDE);
    let mut client = kit.client().await;
    let thread = started(&mut client, kit.path("work")).await;
    stopped(&mut client, thread).await;

    let mut watcher = kit.client().await;
    watcher.call(Action::Watch).await;
    let list = watcher.call(Action::List).await;
    watcher.done(list).await;
    change(&mut client, thread, ListingChange::Settle { on: true }).await;
    let settled = next_update(&mut watcher).await;
    assert_eq!(settled.thread, thread);

    // A mark that the runner holds already says nothing, or the hub and the daemon would ring
    // each other without end.
    let kept = listings(&mut client).await;
    let marks = kept
        .iter()
        .find(|listing| listing.thread == thread)
        .expect("the settle is kept")
        .marks;
    change(&mut client, thread, ListingChange::Adopt { marks }).await;
    change(&mut client, thread, ListingChange::Settle { on: false }).await;
    let back = next_update(&mut watcher).await;
    assert_eq!(back.seq, settled.seq + 1);
}

/// A settle on the phone has the time of the hub, and the clock of this computer can be behind it.
#[tokio::test]
async fn th61_a_prompt_is_after_a_mark_of_a_clock_that_is_ahead_also_after_a_restart() {
    let mut kit = Kit::with(CLAUDE_KEEPS);
    let mut client = kit.client().await;
    let thread = started(&mut client, kit.path("work")).await;
    let settled = chrono::Utc::now() + chrono::TimeDelta::minutes(3);
    let marks = Marks {
        settled_at: Some(settled),
        ..Marks::default()
    };
    change(&mut client, thread, ListingChange::Adopt { marks }).await;
    assert!(prompted(&mut client, thread).await > Some(settled));

    let later = Marks {
        settled_at: Some(settled + chrono::TimeDelta::minutes(3)),
        ..Marks::default()
    };
    change(&mut client, thread, ListingChange::Adopt { marks: later }).await;
    drop(client);
    kit.end_runner();
    kit.start();
    let mut client = kit.client().await;
    assert!(prompted(&mut client, thread).await > later.settled_at);
}

/// Sends a prompt to `thread`, and gives the time that its row says for the newest prompt.
async fn prompted(client: &mut Client, thread: Uuid) -> Option<chrono::DateTime<chrono::Utc>> {
    let send = client
        .call(Action::Send {
            thread,
            text: "go on".to_owned(),
            attachments: Vec::new(),
            skills: Vec::new(),
        })
        .await;
    assert_eq!(client.done(send).await, Outcome::Ok);
    let list = client.call(Action::List).await;
    let Outcome::Threads { threads, .. } = client.done(list).await else {
        panic!("threads")
    };
    let row = threads.iter().find(|row| row.id == thread);
    row.expect("the thread is listed").prompted
}
