use std::sync::Arc;

use tokio::sync::{Mutex as AsyncMutex, mpsc};

use super::{holder_state, locked, take_place};
use crate::threads::wire::{self, Action, Command, Event, Outcome, Stream};
use crate::threads::{commands, program};

#[tokio::test]
async fn h8_the_new_connection_replays_retained_lines_before_receiving_live_output() {
    let dir = tempfile::tempdir().unwrap();
    let shared = holder_state(dir.path(), 0, vec![]);
    let thread = "reconnecting".to_owned();
    {
        let mut state = locked(&shared);
        let slot = state.new_slot(42, None, None);
        state.threads.insert(thread.clone(), slot);
    }
    program::read(
        Arc::clone(&shared),
        thread.clone(),
        Stream::Out,
        &b"old\n"[..],
    )
    .await;
    let (sender, mut events) = mpsc::unbounded_channel();
    assert!(take_place(&shared, 1, sender));
    program::read(
        Arc::clone(&shared),
        thread.clone(),
        Stream::Out,
        &b"early\n"[..],
    )
    .await;
    assert!(
        events.try_recv().is_err(),
        "early output remains in the outbox"
    );
    let relay = Event::RemoteCode {
        frame: "remote reply".into(),
    };
    locked(&shared).send(&relay);
    assert_eq!(next(&mut events), relay);

    let turn = Arc::new(AsyncMutex::new(()));
    let command = Command {
        id: 9,
        action: Action::Hello {
            version: wire::VERSION,
            git_reads: false,
        },
    };
    assert_eq!(
        commands::run(&shared, command, turn.lock_owned().await).await,
        Outcome::Ok
    );
    assert!(matches!(next(&mut events), Event::Hello { .. }));
    assert_line(next(&mut events), 1, &["old", "early"]);
    assert_eq!(
        next(&mut events),
        Event::Done {
            id: 9,
            outcome: Outcome::Ok
        }
    );

    program::read(Arc::clone(&shared), thread, Stream::Out, &b"live\n"[..]).await;
    assert_line(next(&mut events), 3, &["live"]);
    assert!(events.try_recv().is_err());
}

fn next(events: &mut mpsc::UnboundedReceiver<String>) -> Event {
    let text = events.try_recv().expect("a holder frame");
    wire::parse(text.as_bytes().trim_ascii_end()).expect("serialized holder event")
}

fn assert_line(event: Event, sequence: u64, expected: &[&str]) {
    let Event::Lines { first, lines, .. } = event else {
        panic!("expected terminal output, got {event:?}");
    };
    assert_eq!(first, sequence);
    assert_eq!(
        lines
            .iter()
            .map(|line| line.text.as_str())
            .collect::<Vec<_>>(),
        expected
    );
}
