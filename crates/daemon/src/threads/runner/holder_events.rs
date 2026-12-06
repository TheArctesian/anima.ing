//! What the holder says to the runner: what it holds after a connection, the lines of the
//! programs, their end, the answer to each command, and a program that waits because the holder
//! keeps its limit of output (THR-113).

mod older;
mod reconnect;
mod refused;

pub(super) use older::Standing;
mod signed_out;
mod started;

use agent_threads::control::{Change, Outcome, Refusal, RunState};
use agent_threads::drive::DriveEvent;
use uuid::Uuid;

use super::log::Kind;
use super::socket::Caller;
use super::thread::Thread;
use super::{Pending, Runner, Waits};
use crate::threads::wire::{
    self, Action, Event, Exit, Held, Line, Outcome as HolderOutcome, Refusal as HolderRefusal,
    Stream,
};

impl Runner {
    pub(super) async fn holder_event(&mut self, event: Event) {
        match event {
            Event::Hello {
                version,
                threads,
                build,
                ..
            } => self.hello(version, threads, build.as_deref()).await,
            Event::GitReadRoot { .. } => {}
            Event::RemoteCode { frame } => {
                if self.link.current_remote_peer().await {
                    self.remote_holder(&frame).await;
                }
            }
            Event::Done { id, outcome } => self.done(id, outcome).await,
            Event::Lines {
                thread,
                first,
                lines,
            } => self.lines(&thread, first, lines).await,
            Event::Waiting { thread } => self.waiting(&thread),
            Event::Exited { thread, exit } => self.exited(&thread, exit).await,
        }
    }

    /// After a connection: a holder of a different version takes no start (THR-113); a thread
    /// that the holder does not hold any more stopped; a program the holder holds that no
    /// thread knows is ended (THR-049); a start whose answer was lost is settled.
    async fn hello(&mut self, version: u32, held: Vec<Held>, build: Option<&str>) {
        self.holder.fits = version == wire::VERSION;
        self.holder.quitting = false;
        self.holder.quit_command = None;
        // Compared with the file that a new holder would start from, so that a holder that a
        // new start would not change is never replaced (no loop of ends and starts).
        // A holder of the same file is never older, also when its protocol differs: then this
        // runner is the old one and ends with the next restart of the daemon.
        let next = wire::build_of(&self.program);
        self.holder.older = next.is_some() && build != next.as_deref();
        self.holder.newer = !self.holder.fits && !self.holder.older;
        if self.holder.older {
            tracing::warn!(
                holder = version,
                runner = wire::VERSION,
                "the holder is older than the daemon; it is replaced when no thread runs"
            );
        }
        self.reconcile(&held).await;
        self.settle_starts().await;
        self.end_unknown(held).await;
        self.save();
        self.replace_older_holder().await;
    }

    /// Each thread that the holder does not hold, or holds ended, stops.
    async fn reconcile(&mut self, held: &[Held]) {
        let ids: Vec<Uuid> = self.threads.keys().copied().collect();
        for id in ids {
            let found = held.iter().find(|entry| entry.thread == id.to_string());
            let Some(thread) = self
                .threads
                .get_mut(&id)
                .filter(|thread| thread.row.state != RunState::Stopped)
            else {
                continue;
            };
            let steps = match found {
                None => thread.lost(),
                Some(Held {
                    exit: Some(exit), ..
                }) => thread.exited(exit.code, exit.signal),
                Some(_) => thread.recovered(),
            };
            // The link is new: a command that does not reach it is found by the loop.
            let _ = self.apply(id, steps).await;
        }
    }

    /// Each program the holder holds that no running thread knows ends, or is forgotten when
    /// it ended (THR-049).
    async fn end_unknown(&mut self, held: Vec<Held>) {
        for entry in held {
            let known = Uuid::parse_str(&entry.thread)
                .ok()
                .and_then(|id| self.threads.get(&id))
                .is_some_and(|thread| thread.row.state != RunState::Stopped);
            if known {
                continue;
            }
            let thread = entry.thread;
            let action = if entry.exit.is_some() {
                Action::Forget { thread }
            } else {
                Action::Stop { thread }
            };
            self.command(action).await;
        }
    }

    /// The starts whose answer the old link lost: a program that the holder holds began; one
    /// that it does not hold is refused.
    async fn settle_starts(&mut self) {
        let starts: Vec<u64> = self
            .waits
            .for_holder(self.link.origin())
            .filter(|(_, waits)| matches!(waits, Waits::Start { .. }))
            .map(|(command, _)| command)
            .collect();
        for command in starts {
            let Some(Waits::Start {
                thread,
                back,
                prompt,
                files,
            }) = self.waits.take(command, self.link.origin())
            else {
                continue;
            };
            let running = self
                .threads
                .get(&thread)
                .is_some_and(|thread| thread.row.state != RunState::Stopped);
            let result = if running {
                self.began(thread, &prompt, &files, &back).await
            } else {
                self.threads.remove(&thread);
                self.attached.give_back(thread);
                // The launcher lets go of the seat of the thread at once.
                self.rights_now();
                self.finish_child(
                    thread,
                    agent_threads::control::delegation::StartState::Refused,
                );
                Some(refused(Refusal::Holder))
            };
            if let Some(result) = result {
                self.answer_late(Some(&back), Some(thread), result);
            }
        }
    }

    async fn lines(&mut self, key: &str, first: u64, lines: Vec<Line>) {
        let Some(id) = Uuid::parse_str(key)
            .ok()
            .filter(|id| self.threads.contains_key(id))
        else {
            return;
        };
        let before = self.threads.get(&id).map(Thread::record_key);
        let mut last = self.read_up_to.get(&id).copied().unwrap_or(0);
        let mut signed_out = false;
        for (at, line) in lines.into_iter().enumerate() {
            let seq = first + at as u64;
            if seq <= last {
                continue;
            }
            last = seq;
            let Some(thread) = self.threads.get_mut(&id) else {
                return;
            };
            let steps = match line.stream {
                Stream::Out => thread.line(&line.text, &mut Uuid::now_v7),
                Stream::Err => {
                    thread.error_line(&line.text);
                    Vec::new()
                }
            };
            signed_out |= steps.iter().any(signed_out::not_logged_in);
            // A held-back line is not a lost link: the next lines are read.
            if let Err(super::NotSent::LinkDown) = self.apply(id, steps).await {
                break;
            }
            if line.stream == Stream::Out {
                self.delegated_brief_reply(id, &line.text);
            }
        }
        if signed_out {
            self.tell_sign_in(id).await;
        }
        self.read_up_to.insert(id, last);
        // The record holds the open requests before the holder drops their lines (THR-030); a
        // line that changed nothing of the record does not write it again.
        let after = self.threads.get(&id).map(Thread::record_key);
        let marked = self.mark_started(id);
        if after != before || marked {
            self.save();
        }
        self.command(Action::Ack {
            thread: key.to_owned(),
            seq: last,
        })
        .await;
    }

    /// The holder keeps its limit of output of a program that the runner did not read: the
    /// program waits, and the thread says so (THR-113).
    fn waiting(&mut self, key: &str) {
        let Some(id) = Uuid::parse_str(key).ok() else {
            return;
        };
        tracing::warn!(%id, "the holder keeps its limit of output of a thread");
        self.publish(
            id,
            Change::Said {
                event: DriveEvent::Notice {
                    text: "The program waits: the holder keeps its limit of output that the runner did not read.".to_owned(),
                },
            },
        );
    }

    async fn exited(&mut self, key: &str, exit: Exit) {
        let Some(id) = Uuid::parse_str(key).ok() else {
            return;
        };
        let Some(thread) = self.threads.get_mut(&id) else {
            return;
        };
        let relayed = thread.row.provider_address.is_some();
        let steps = match self.silence.ended(id) {
            Some(why) => thread.ended_because(why),
            None => thread.exited(exit.code, exit.signal),
        };
        let _ = self.apply(id, steps).await;
        self.side_chat_ended(id);
        self.delegated_brief_unconfirmed(id);
        if relayed {
            self.note(Kind::Relay, Some(id), "pass-through ended");
        }
        self.save();
        self.command(Action::Forget {
            thread: key.to_owned(),
        })
        .await;
    }

    /// The answer of the holder to a command that a call waits for.
    async fn done(&mut self, command: u64, outcome: HolderOutcome) {
        let origin = self.link.origin();
        if self.waits.foreign(command, origin)
            || self.unanswered.foreign(command, origin)
            || self.quit_answered(command, &outcome)
        {
            return;
        }
        let sent = self.unanswered.take(command, origin);
        let Some(waits) = self.waits.take(command, self.link.origin()) else {
            if let HolderOutcome::Refused { why } = outcome {
                self.not_taken(sent, why);
            }
            return;
        };
        let (back, thread, result) = match waits {
            Waits::Start {
                thread,
                back,
                prompt,
                files,
            } => {
                let Some(result) = self
                    .start_done(thread, (&prompt, &files, &back), &outcome)
                    .await
                else {
                    return;
                };
                (Some(back), Some(thread), result)
            }
            Waits::Stop { back } => {
                let result = match outcome {
                    HolderOutcome::Stopped { all_ended, .. } => Outcome::Stopped { all_ended },
                    HolderOutcome::Refused { .. } => refused(Refusal::Holder),
                    _ => Outcome::Ok,
                };
                (Some(back), None, result)
            }
            Waits::Send(prompt) => {
                let (thread, result) = self.prompt_answered(&prompt, &outcome).await;
                (prompt.back, Some(thread), result)
            }
            Waits::Answer(pending) => {
                let result = self.answered(&pending, &outcome).await;
                (Some(pending.back), Some(pending.thread), result)
            }
        };
        self.answer_late(back.as_ref(), thread, result);
    }

    /// Answers a call that waited for the holder; a refusal goes to the log first (THR-044), as
    /// the refusal of a call that did not wait does.
    fn answer_late(&mut self, back: Option<&Caller>, thread: Option<Uuid>, result: Outcome) {
        if let Outcome::Refused { why } = &result {
            self.note(Kind::Refusal, thread, super::calls::refusal_word(why));
        }
        if let Some(back) = back {
            back.answer(result);
        }
    }

    async fn answered(&mut self, pending: &Pending, outcome: &HolderOutcome) -> Outcome {
        let Some(thread) = self.threads.get_mut(&pending.thread) else {
            return refused(Refusal::UnknownThread);
        };
        if let Some(why) = taken(outcome) {
            thread.answer_failed(pending.request);
            return refused(why);
        }
        let steps = thread.answered(pending.request);
        self.note(Kind::Answer, Some(pending.thread), pending.word);
        let _ = self.apply(pending.thread, steps).await;
        self.save();
        Outcome::Ok
    }
}

/// Why the holder did not take a line, or `None` when it did.
pub(super) const fn taken(outcome: &HolderOutcome) -> Option<Refusal> {
    match outcome {
        HolderOutcome::Refused {
            why: HolderRefusal::InputClosed | HolderRefusal::UnknownThread,
        } => Some(Refusal::NotRunning),
        HolderOutcome::Refused { .. } => Some(Refusal::Holder),
        _ => None,
    }
}

pub(super) const fn refused(why: Refusal) -> Outcome {
    Outcome::Refused { why }
}
