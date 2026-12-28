//! One channel of the supervisor after the handshake (K12 Sections 4.4, 5 and 7): it sends
//! `ready`, answers the frames of the hub, forwards the reports of the runs, sends `ping` each
//! 15 seconds, ends after 45 seconds of silence, and sends `ready` again when its surroundings
//! change. The reader is a task with a bounded queue; the record of the runs is behind a
//! synchronous lock that no `await` holds. The log names the type of a frame, never its content.

use std::{sync::Arc, time::Duration};

use anima_runner_channel::{
    frame,
    message::{
        RunState, StopReason, decode_from_hub,
        from_hub::{Command, FromHub, Install, Payload, Start},
        from_runner::{CommandResult, FromRunner, State},
    },
};
use tokio::{
    io::{AsyncRead, AsyncWrite, AsyncWriteExt as _},
    sync::{mpsc, watch},
    time::{Instant, MissedTickBehavior, interval_at},
};

use super::{
    Context,
    life::{self, code},
    runs::{Commanded, Runs, Surroundings, Taken},
};
use crate::{health, limits};

/// The size of the queue between the reader and the loop.
pub const QUEUE: usize = 64;
const PING_EVERY: Duration = Duration::from_secs(15);
const SILENT_LIMIT: Duration = Duration::from_secs(45);
const SURVEY_EVERY: Duration = Duration::from_secs(60);
/// The longest wait for the runs to end at a stop of the container (K12 Section 7.5).
const STOPPING: Duration = Duration::from_secs(25);

/// Why a channel ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Close {
    Ended,
    Silent,
    Malformed,
    Broken,
    Shutdown,
}

const fn stop_word(reason: StopReason) -> &'static str {
    match reason {
        StopReason::Operator => "operator",
        StopReason::BotStopped => "bot_stopped",
        StopReason::SignInRemoved => "sign_in_removed",
        StopReason::Update => "update",
        StopReason::Expired => "expired",
    }
}

fn changed(old: &Surroundings, new: &Surroundings) -> bool {
    old.egress != new.egress
        || match (&old.limits, &new.limits) {
            (Some(old), Some(new)) => limits::moved(old, new),
            (None, None) => false,
            _ => true,
        }
}

async fn send<W: AsyncWrite + Unpin>(writer: &mut W, message: &FromRunner) -> Result<(), Close> {
    let bytes = message.encode().map_err(|_| Close::Broken)?;
    frame::write(writer, &bytes)
        .await
        .map_err(|_| Close::Broken)
}

fn start(context: &Context, start: Box<Start>, surroundings: Surroundings) -> Option<FromRunner> {
    health::withdraw(&context.data);
    let taken = context
        .life
        .record()
        .admit(&start, surroundings, health::draining(&context.data));
    let run = start.run;
    match taken {
        Taken::Known(state) => Some(FromRunner::State(State {
            run,
            state,
            cause: None,
        })),
        Taken::Refused(cause) => Some(FromRunner::State(State {
            run,
            state: RunState::Refused,
            cause: Some(cause),
        })),
        Taken::Started {
            slot,
            stopped,
            renewals,
            commands,
        } => {
            let held = life::Held {
                slot,
                stopped,
                renewals,
                commands,
            };
            tokio::spawn(life::live(Arc::clone(&context.life), start, held));
            None
        }
    }
}

/// The answer to one frame of the hub, or the end of the channel.
fn react(
    context: &Context,
    frame: FromHub,
    surroundings: Surroundings,
) -> Result<Option<FromRunner>, Close> {
    tracing::debug!(frame = frame.kind(), run = ?frame.run(), "runner.frame");
    let record = || context.life.record();
    Ok(match frame {
        FromHub::Hello(_) | FromHub::Welcome(_) => return Err(Close::Malformed),
        FromHub::Ping => Some(FromRunner::Pong),
        FromHub::Pong => None,
        FromHub::Ack(ack) => {
            record().ack(ack.run, ack.sequence);
            None
        }
        FromHub::RefreshAck(ack) => {
            record().answered(ack.run, ack.outcome, ack.copy);
            None
        }
        FromHub::Start(frame) => start(context, frame, surroundings),
        FromHub::Stop(stop) => {
            record().stop(stop.run, code(stop_word(stop.reason)));
            None
        }
        FromHub::ForgetSignIn(forget) => {
            record().forget(forget.program, forget.copy);
            None
        }
        FromHub::Install(install) => {
            queue_install(context, install);
            None
        }
        FromHub::Login(login) => {
            health::withdraw(&context.data);
            context.logins.begin(&login)
        }
        FromHub::LoginReply(reply) => {
            context.logins.reply(reply);
            None
        }
        FromHub::LoginCancel(cancel) => {
            context.logins.cancel(cancel.login);
            None
        }
        FromHub::Command(command) => commanded(&record(), command).map(FromRunner::CommandResult),
    })
}

/// The answer to a command (K12 Section 7.4): a new git token goes to its run at once; a prompt,
/// an answer or a stop of a person goes to the drive of its session, which answers it later, so
/// only its refusal comes now (`no_process` for a run of a bot, THR-275).
fn commanded(record: &Runs, command: Command) -> Option<CommandResult> {
    let cause = match command.payload {
        Payload::Git(git) => record.renew(command.run, git).err(),
        Payload::Other(payload) => {
            let commanded = Commanded {
                id: command.id,
                payload,
            };
            Some(record.command(command.run, commanded).err()?)
        }
    };
    Some(CommandResult {
        id: command.id,
        outcome: code(if cause.is_none() {
            "recorded"
        } else {
            "refused"
        }),
        cause: cause.map(code),
    })
}

/// Hands an install to the one install task; a full queue drops it (K12 Section 6).
fn queue_install(context: &Context, install: Install) {
    if context.installs.try_send(install).is_err() {
        tracing::warn!(cause = "queue", "runner.install.dropped");
    }
}

/// The queues of one channel: the frames of the reader, the reports of the runs, and the stop of
/// the container.
pub struct Queues<'queues> {
    pub outbound: &'queues mut mpsc::Receiver<FromRunner>,
    pub shutdown: &'queues mut watch::Receiver<bool>,
}

/// Serves one channel until it ends.
pub async fn serve<S>(stream: S, context: &Context, queues: Queues<'_>) -> Close
where
    S: AsyncRead + AsyncWrite + Send + Unpin + 'static,
{
    let (mut reader, writer) = tokio::io::split(stream);
    let (inbound_tx, inbound) = mpsc::channel(QUEUE);
    let reading = tokio::spawn(async move {
        loop {
            let message = match frame::read(&mut reader).await {
                Ok(Some(bytes)) => decode_from_hub(&bytes).map_err(|_| Close::Malformed),
                Ok(None) => Err(Close::Ended),
                Err(_) => Err(Close::Malformed),
            };
            let end = message.is_err();
            if inbound_tx.send(message).await.is_err() || end {
                break;
            }
        }
    });
    let now = Instant::now();
    let mut channel = Channel {
        writer,
        context,
        surroundings: context.survey.survey().await,
        heard: now,
        stopping: None,
    };
    let close = channel.run(inbound, queues, now).await;
    context.logins.cancel_all();
    health::withdraw(&context.data);
    reading.abort();
    drop(channel.writer.shutdown().await);
    close
}

struct Channel<'context, W> {
    writer: W,
    context: &'context Context,
    surroundings: Surroundings,
    heard: Instant,
    stopping: Option<Instant>,
}

impl<W: AsyncWrite + Unpin> Channel<'_, W> {
    fn stopped(&self) -> bool {
        self.stopping.is_some_and(|since| {
            since.elapsed() >= STOPPING
                || (self.context.life.record().all().is_empty() && self.context.logins.idle())
        })
    }

    fn heard(
        &mut self,
        frame: Option<Result<FromHub, Close>>,
    ) -> Result<Option<FromRunner>, Close> {
        let frame = frame.unwrap_or(Err(Close::Ended))?;
        self.heard = Instant::now();
        react(self.context, frame, self.surroundings)
    }

    fn ping(&self) -> Result<Option<FromRunner>, Close> {
        if self.heard.elapsed() >= SILENT_LIMIT {
            return Err(Close::Silent);
        }
        drop(health::touch(&self.context.data));
        let record = self.context.life.record();
        health::advertise(
            &self.context.data,
            self.surroundings,
            record.open_slots(),
            self.stopping.is_none()
                && record.all().is_empty()
                && self.context.logins.idle()
                && !self.context.installer.catalogue.is_empty(),
        );
        Ok(Some(FromRunner::Ping))
    }

    async fn survey(&mut self) -> Option<FromRunner> {
        let fresh = self.context.survey.survey().await;
        let moved = changed(&self.surroundings, &fresh);
        if moved {
            health::withdraw(&self.context.data);
        }
        self.surroundings = fresh;
        moved.then(|| self.context.ready(fresh))
    }

    fn stop(&mut self) -> Option<FromRunner> {
        super::stop_all(self.context, "update");
        self.context.logins.cancel_all();
        self.stopping = Some(Instant::now());
        None
    }

    async fn run(
        &mut self,
        mut inbound: mpsc::Receiver<Result<FromHub, Close>>,
        queues: Queues<'_>,
        now: Instant,
    ) -> Close {
        if let Err(close) = send(&mut self.writer, &self.context.ready(self.surroundings)).await {
            return close;
        }
        let (mut ping, mut survey) = (
            interval_at(now + PING_EVERY, PING_EVERY),
            interval_at(now + SURVEY_EVERY, SURVEY_EVERY),
        );
        ping.set_missed_tick_behavior(MissedTickBehavior::Delay);
        survey.set_missed_tick_behavior(MissedTickBehavior::Delay);
        loop {
            if self.stopped() {
                return Close::Shutdown;
            }
            let reply = tokio::select! {
                frame = inbound.recv() => self.heard(frame),
                Some(message) = queues.outbound.recv() => Ok(Some(message)),
                _ = ping.tick() => self.ping(),
                _ = survey.tick() => Ok(self.survey().await),
                Ok(()) = queues.shutdown.changed(), if self.stopping.is_none() => Ok(self.stop()),
            };
            let sent = match reply {
                Err(close) => return close,
                Ok(Some(message)) => send(&mut self.writer, &message).await,
                Ok(None) => Ok(()),
            };
            if let Err(close) = sent {
                return close;
            }
        }
    }
}
