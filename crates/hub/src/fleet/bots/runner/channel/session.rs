//! One admitted channel (K12 Sections 4.4 and 5.2): the frames from the runner, the queue to it,
//! the live checks, and its end. A frame that breaks the protocol, ten frames of unknown runs in
//! one minute, or 45 seconds of silence end it.

use std::sync::Arc;

use anima_runner_channel::{
    frame,
    message::{
        FromHub, FromRunner, InstallOutcome, Malformed, ProgramVersion, RefreshOutcome, StopReason,
        decode_from_runner,
        from_hub::{RefreshAck, Stop},
        from_runner::{Installed, Ready},
    },
};
use tokio::{
    io::{AsyncRead, AsyncWrite},
    sync::{mpsc, oneshot},
    time::Instant,
};

use super::{
    Link, QUEUE, StoreFrame, Timing,
    runs::{RefreshVerdict, RunReport},
};
use crate::clock::Clock;

/// How a channel ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ending {
    /// The runner closed it.
    Closed,
    /// Nothing came for the silent limit.
    Silent,
    /// A frame broke the protocol, or ten frames named unknown runs in one minute.
    Malformed,
    /// A newer runner was admitted, or the hub stops.
    Replaced,
    /// The hub could not write to the runner.
    Broken,
}

impl Ending {
    /// The word of a log line.
    #[must_use]
    pub const fn word(self) -> &'static str {
        match self {
            Self::Closed => "closed",
            Self::Silent => "silent",
            Self::Malformed => "malformed",
            Self::Replaced => "replaced",
            Self::Broken => "broken",
        }
    }
}

/// What one frame from the runner asks of the session.
enum Action {
    Send(FromHub),
    Forward(mpsc::Sender<RunReport>, RunReport),
    End(Ending),
}

/// Reads frames from the runner into a bounded queue; a full queue stops the read, so the runner
/// waits (Section 6.15.3).
async fn read_frames<R: AsyncRead + Unpin>(
    mut reader: R,
    inbound: mpsc::Sender<Result<FromRunner, Ending>>,
) {
    loop {
        let read = match frame::read(&mut reader).await {
            Ok(Some(body)) => decode_from_runner(&body).map_err(|_: Malformed| Ending::Malformed),
            Ok(None) => Err(Ending::Closed),
            Err(_) => Err(Ending::Malformed),
        };
        let last = read.is_err();
        if inbound.send(read).await.is_err() || last {
            return;
        }
    }
}

async fn write<W: AsyncWrite + Unpin>(writer: &mut W, message: &FromHub) -> Result<(), Ending> {
    let body = message.encode().map_err(|_| Ending::Broken)?;
    frame::write(writer, &body)
        .await
        .map_err(|_| Ending::Broken)
}

/// Serves one admitted channel until it ends. `replaced` ends it from outside.
pub async fn serve<S: AsyncRead + AsyncWrite + Send + 'static>(
    stream: S,
    link: Link,
    (timing, clock): (Timing, Arc<dyn Clock>),
    mut replaced: oneshot::Receiver<()>,
) -> Ending {
    let (reader, mut writer) = tokio::io::split(stream);
    let (inbound_tx, mut inbound) = mpsc::channel(QUEUE);
    let reading = tokio::spawn(read_frames(reader, inbound_tx));
    let (outbound_tx, mut outbound) = mpsc::channel(QUEUE);
    *link.outbound() = Some(outbound_tx.clone());
    let mut first_ready = true;
    let (mut heard, mut said) = (Instant::now(), Instant::now());
    let ending = loop {
        let wake = (said + timing.ping_every).min(heard + timing.silent_limit);
        let step = tokio::select! {
            _ = &mut replaced => Err(Ending::Replaced),
            read = inbound.recv() => {
                heard = Instant::now();
                Ok(match read {
                    Some(Ok(message)) => react(&link, message, &mut first_ready, clock.as_ref()),
                    Some(Err(ending)) => vec![Action::End(ending)],
                    None => vec![Action::End(Ending::Closed)],
                })
            }
            Some(message) = outbound.recv() => Ok(vec![Action::Send(message)]),
            () = tokio::time::sleep_until(wake) => {
                if Instant::now() >= heard + timing.silent_limit {
                    Err(Ending::Silent)
                } else {
                    Ok(vec![Action::Send(FromHub::Ping)])
                }
            }
        };
        match step {
            Ok(actions) => match perform(&mut writer, actions).await {
                Ok(wrote) if wrote => said = Instant::now(),
                Ok(_) => {}
                Err(ending) => break ending,
            },
            Err(ending) => break ending,
        }
    };
    reading.abort();
    let mut current = link.outbound();
    if current
        .as_ref()
        .is_some_and(|live| live.same_channel(&outbound_tx))
    {
        *current = None;
    }
    drop(current);
    if ending != Ending::Replaced {
        link.record().lost();
        link.logins().lost();
    }
    ending
}

/// Carries out the actions of one frame; whether a frame went to the runner.
async fn perform<W: AsyncWrite + Unpin>(
    writer: &mut W,
    actions: Vec<Action>,
) -> Result<bool, Ending> {
    let mut wrote = false;
    for action in actions {
        match action {
            Action::Send(message) => {
                write(writer, &message).await?;
                wrote = true;
            }
            // A feed whose receiver is gone drops the report: the code that started the run
            // stopped listening (TH193 owns it).
            Action::Forward(feed, report) => drop(feed.send(report).await),
            Action::End(ending) => return Err(ending),
        }
    }
    Ok(wrote)
}

/// What one frame of the admitted runner asks (K12 Section 5.2). No lock is held after it.
fn react(
    link: &Link,
    message: FromRunner,
    first_ready: &mut bool,
    clock: &dyn Clock,
) -> Vec<Action> {
    let now = clock.now();
    link.record().seen(now);
    tracing::debug!(frame = message.kind(), run = ?message.run(), "a frame of the runner");
    match message {
        FromRunner::Hello(_) => vec![Action::End(Ending::Malformed)],
        FromRunner::Ready(ready) => on_ready(link, *ready, first_ready),
        FromRunner::Installed(installed) => on_installed(link, installed),
        FromRunner::Ping => vec![Action::Send(FromHub::Pong)],
        FromRunner::Pong => Vec::new(),
        FromRunner::CommandResult(result) => {
            let feed = link.runs().answered(result.id);
            routed(link, feed, RunReport::CommandResult(result), now)
        }
        FromRunner::Refresh(refresh) => on_refresh(link, refresh, now),
        FromRunner::LoginStep(step) => {
            link.logins().step(step);
            Vec::new()
        }
        FromRunner::LoginDone(done) => {
            link.logins().done(done);
            Vec::new()
        }
        FromRunner::State(state) => {
            let feed = link.runs().feed(state.run, false);
            if feed.is_some() {
                link.record().reported(&state);
            }
            routed(link, feed, RunReport::State(state), now)
        }
        FromRunner::Events(events) => {
            let feed = link.runs().feed(events.run, false);
            routed(link, feed, RunReport::Events(events), now)
        }
        FromRunner::Offer(offer) => {
            let feed = link.runs().feed(offer.run, false);
            routed(link, feed, RunReport::Offer(offer), now)
        }
        FromRunner::Ended(ended) => {
            link.record().ended(ended.run);
            let feed = link.runs().feed(ended.run, true);
            routed(link, feed, RunReport::Ended(ended), now)
        }
    }
}

/// Forwards a report to the feed of its run, or drops it and counts the unknown run.
fn routed(
    link: &Link,
    feed: Option<mpsc::Sender<RunReport>>,
    report: RunReport,
    now: chrono::DateTime<chrono::Utc>,
) -> Vec<Action> {
    match feed {
        Some(feed) => vec![Action::Forward(feed, report)],
        None if link.runs().strike(now) => vec![Action::End(Ending::Malformed)],
        None => Vec::new(),
    }
}

fn on_refresh(
    link: &Link,
    refresh: anima_runner_channel::message::from_runner::Refresh,
    now: chrono::DateTime<chrono::Utc>,
) -> Vec<Action> {
    let run = refresh.run;
    let verdict = link.runs().refresh(&refresh, now);
    let refused = vec![Action::Send(FromHub::RefreshAck(RefreshAck {
        run,
        outcome: RefreshOutcome::Refused,
        copy: None,
    }))];
    match verdict {
        // A refresh that no task can take is dropped, and its bytes are wiped.
        RefreshVerdict::Keep(account) => match link.to_store(StoreFrame::Refresh(account, refresh))
        {
            Ok(()) => Vec::new(),
            Err(_) => refused,
        },
        RefreshVerdict::Refused => refused,
        RefreshVerdict::Unknown => routed(link, None, RunReport::Lost, now),
    }
}

/// Records an installed program for `hubRunner`, and hands the frame to the store for its audit
/// entry (BOT-062). A full queue loses the entry, never the record: the log names the program.
fn on_installed(link: &Link, installed: Installed) -> Vec<Action> {
    if installed.outcome != InstallOutcome::Failed {
        link.record().installed(ProgramVersion {
            program: installed.program,
            version: installed.version.clone(),
        });
    }
    let program = installed.program;
    if link.to_store(StoreFrame::Installed(installed)).is_err() {
        tracing::warn!(
            job = "runner",
            program = program.as_str(),
            "the audit entry of an install found no room"
        );
    }
    Vec::new()
}

/// Records `ready`; at the first `ready` of a channel, sends each `forgetSignIn` that waited for
/// a channel (K12 Section 8.3), stops each run that the hub did not start and ends each run that
/// the runner no longer lists (K12 Section 4.4).
fn on_ready(link: &Link, ready: Ready, first_ready: &mut bool) -> Vec<Action> {
    let mut actions = Vec::new();
    if std::mem::take(first_ready) {
        actions.extend(
            link.waiting_forgets()
                .into_iter()
                .map(|forget| Action::Send(FromHub::ForgetSignIn(forget))),
        );
        let reconciled = link.runs().reconcile(&ready.runs);
        actions.extend(reconciled.stop.into_iter().map(|run| {
            Action::Send(FromHub::Stop(Stop {
                run,
                reason: StopReason::Expired,
            }))
        }));
        actions.extend(
            reconciled
                .lost
                .into_iter()
                .map(|feed| Action::Forward(feed, RunReport::Lost)),
        );
    }
    link.record().ready(ready);
    actions
}
