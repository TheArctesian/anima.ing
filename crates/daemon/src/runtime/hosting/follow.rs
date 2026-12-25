//! Volatile K10 follow owner. It has no work journal entry or saved output.

use std::{collections::VecDeque, sync::Arc, time::Duration};

use anima_applications_wire::{FollowEnd, FollowFrame};
use chrono::Utc;
use daemon_core::wire::{
    Held, Lease, WorkState,
    container_follow::{Chunk, Line, MAX_BYTES, MAX_LINES},
};
use serde_json::{Value, json};
use tokio::{
    sync::mpsc,
    task::{Id, JoinHandle, JoinSet},
    time::{self, Instant},
};

use crate::{
    applications::{Client, PreparedFollow},
    hub::answer::Answer,
};

use super::{execution::Authority, reports};

const PAUSE: Duration = Duration::from_secs(2);
const SLOTS: usize = 2;

#[cfg(target_os = "linux")]
pub(super) fn protect_process() {
    use rustix::process::{DumpableBehavior, set_dumpable_behavior};
    if cfg!(feature = "disposable-follow")
        && set_dumpable_behavior(DumpableBehavior::NotDumpable).is_err()
    {
        tracing::warn!("Could not protect the disposable log follow holder");
    }
}

#[cfg(target_os = "linux")]
pub(super) fn private_process() -> bool {
    use rustix::process::{DumpableBehavior, dumpable_behavior};
    cfg!(feature = "disposable-follow")
        && dumpable_behavior().ok() == Some(DumpableBehavior::NotDumpable)
}

/// A Mac has no call that keeps a process from a memory dump, so it offers no follow.
#[cfg(target_os = "macos")]
pub(super) const fn protect_process() {}

#[cfg(target_os = "macos")]
pub(super) const fn private_process() -> bool {
    false
}

#[derive(Default)]
pub(super) struct Follows {
    held: Vec<(Id, Held)>,
    runs: JoinSet<()>,
}

impl Follows {
    pub(super) fn holds(&self) -> impl Iterator<Item = Held> + '_ {
        self.held.iter().map(|(_, held)| *held)
    }

    pub(super) fn tick(&mut self) {
        while let Some(answer) = self.runs.try_join_next_with_id() {
            let id = match answer {
                Ok((id, ())) => id,
                Err(error) => error.id(),
            };
            self.held.retain(|(task, _)| *task != id);
        }
    }

    pub(super) fn start(
        &mut self,
        client: Arc<Client>,
        authority: Authority,
        (held, lease, item): (Held, Lease, Value),
    ) {
        self.tick();
        if !private_process()
            || self.held.len() >= SLOTS
            || self.holds().any(|active| active == held)
            || lease.until <= Utc::now()
        {
            return;
        }
        let task = self.runs.spawn(async move {
            follow(&client, &authority, (held, lease, item)).await;
        });
        self.held.push((task.id(), held));
    }
}

struct Reader {
    lines: mpsc::Receiver<FollowFrame>,
    task: JoinHandle<()>,
}

impl Reader {
    fn new(mut local: PreparedFollow) -> Self {
        let (send, lines) = mpsc::channel(32);
        let task = tokio::spawn(async move {
            while let Ok(frame) = local.next().await {
                let ended = matches!(frame, FollowFrame::End { .. });
                if send.send(frame).await.is_err() || ended {
                    return;
                }
            }
        });
        Self { lines, task }
    }
}

impl Drop for Reader {
    fn drop(&mut self) {
        self.task.abort();
    }
}

async fn follow(client: &Client, authority: &Authority, (held, lease, item): (Held, Lease, Value)) {
    let now = Instant::now();
    let absolute = now
        + Duration::from_secs(
            item["limits"]["seconds"]
                .as_u64()
                .unwrap_or_default()
                .min(900),
        );
    let initial = (lease.until - Utc::now()).to_std().unwrap_or_default();
    let mut window = Window {
        until: absolute.min(now + initial.min(Duration::from_secs(20))),
        absolute,
        next: now,
    };
    let Ok(Ok(mut local)) = time::timeout_at(window.until, client.prepare_follow(&item)).await
    else {
        stopped(authority, held, FollowEnd::TargetLost).await;
        return;
    };
    let mut sequence = 1;
    if report(authority, held, (sequence, Vec::new()), &mut window)
        .await
        .is_none()
        || !matches!(
            time::timeout_at(window.until, local.start()).await,
            Ok(Ok(()))
        )
    {
        return;
    }
    let mut reader = Reader::new(local);
    let mut queued = VecDeque::new();
    let reason = loop {
        if !matches!(
            time::timeout_at(window.until, client.current()).await,
            Ok(true)
        ) || !window.ready().await
        {
            return;
        }
        let (lines, end) = batch(&mut reader.lines, &mut queued);
        if let Some(reason) = end {
            break reason;
        }
        let Some(next) = report(authority, held, (sequence, lines), &mut window).await else {
            return;
        };
        sequence = next;
    };
    drop(reader);
    if window.ready().await {
        stopped(authority, held, reason).await;
    }
}

fn batch(
    receiver: &mut mpsc::Receiver<FollowFrame>,
    queued: &mut VecDeque<Line>,
) -> (Vec<Line>, Option<FollowEnd>) {
    let mut lines = Vec::new();
    let mut bytes = 0;
    for _ in 0..MAX_LINES {
        let line = if let Some(line) = queued.pop_front() {
            line
        } else {
            match receiver.try_recv() {
                Ok(FollowFrame::Line { text, cut }) => Line { text, cut },
                Ok(FollowFrame::End { reason }) => return (lines, Some(reason)),
                Err(mpsc::error::TryRecvError::Empty) => break,
                Err(mpsc::error::TryRecvError::Disconnected) => {
                    return (lines, Some(FollowEnd::SourceReset));
                }
            }
        };
        if !line.valid() {
            return (lines, Some(FollowEnd::SourceReset));
        }
        if bytes + line.bytes() > MAX_BYTES {
            queued.push_back(line);
            break;
        }
        bytes += line.bytes();
        lines.push(line);
    }
    (lines, None)
}

struct Window {
    until: Instant,
    absolute: Instant,
    next: Instant,
}

impl Window {
    async fn ready(&self) -> bool {
        time::timeout_at(self.until, time::sleep_until(self.next))
            .await
            .is_ok()
            && Instant::now() < self.until
    }
}

async fn report(
    authority: &Authority,
    held: Held,
    (sequence, lines): (u64, Vec<Line>),
    window: &mut Window,
) -> Option<u64> {
    let expected = sequence.checked_add(lines.len() as u64)?;
    let body = json!({
        "id": held.id, "attempt": held.attempt, "state": "running",
        "containerFollowV1": Chunk { first_sequence: sequence, entries: Some(lines), source_gap: None },
    });
    loop {
        if !window.ready().await {
            return None;
        }
        let sent = Instant::now();
        window.next = sent + PAUSE;
        let request = authority.hub.report_follow(&authority.token, &body);
        let response = time::timeout_at(window.until.min(window.next), request).await;
        match response {
            Ok(Answer::Accepted(ack)) => {
                if ack.next_source_sequence != expected
                    || ack.remaining_seconds == 0
                    || ack.remaining_seconds > 20
                {
                    return None;
                }
                window.until = window
                    .absolute
                    .min(sent + Duration::from_secs(ack.remaining_seconds));
                return (window.until > Instant::now()).then_some(ack.next_source_sequence);
            }
            Ok(Answer::Refused(..)) => return None,
            _ => {}
        }
    }
}

async fn stopped(authority: &Authority, held: Held, reason: FollowEnd) {
    let cause = match reason {
        FollowEnd::Stopped => None,
        FollowEnd::SourceReset => Some("follow_source_reset"),
        FollowEnd::TargetLost => Some("follow_target_lost"),
    };
    let response = reports::terminal(held, WorkState::Stopped, cause, 0);
    if let Ok(body) = serde_json::to_value(response) {
        let _ = time::timeout(PAUSE, authority.hub.report_follow(&authority.token, &body)).await;
    }
}
