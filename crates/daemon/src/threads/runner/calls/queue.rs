//! The calls of the queue of a thread (TH109): only the person makes them, as the queue is the
//! composer of the person. Queue edits go to the private record before they are announced.

use agent_threads::control::{Action, Change, MAX_FRAME, Outcome, Queued, Refusal};
use agent_threads::drive::DriveEvent;
use uuid::Uuid;

use super::super::log::Kind;
use super::super::record::RecordSave;
use super::super::thread::{Step, Thread};
use super::super::{Caller, Runner, Waits};
use super::send::{Sender, SentPrompt};

// List can include all retained rows in one frame. Leave the other half for row metadata.
const QUEUE_WIRE_BUDGET: usize = MAX_FRAME / 2;
const QUEUED_THREADS: usize = 50;

impl Runner {
    pub(super) async fn queue_call(&mut self, action: Action) -> Outcome {
        let id = match &action {
            Action::Queue { thread, .. }
            | Action::Requeue { thread, .. }
            | Action::Unqueue { thread, .. } => *thread,
            _ => return refused(Refusal::BadValue),
        };
        let Some(thread) = self.threads.get_mut(&id) else {
            return refused(Refusal::UnknownThread);
        };
        let previous = thread.row.queued.clone();
        let advance = matches!(action, Action::Queue { .. });
        let removing = matches!(action, Action::Unqueue { .. });
        let review =
            matches!(&action, Action::Unqueue { queued, .. } if thread.review.is_round(*queued))
                .then(|| thread.review.clone());
        let (steps, word) = match edit_queue(thread, action) {
            Ok(edit) => edit,
            Err(why) => return refused(why),
        };
        if !removing && !self.queue_has_room() {
            self.restore_waiting_queue(id, previous);
            return refused(Refusal::CannotChange {
                said: "The runner's saved queues are full. Send or remove a waiting prompt first."
                    .into(),
            });
        }
        let durable = match self.save_record() {
            RecordSave::Synced => true,
            RecordSave::NotInstalled => {
                self.restore_waiting_queue(id, previous);
                if let Some(review) = review
                    && let Some(thread) = self.threads.get_mut(&id)
                {
                    thread.review = review;
                }
                return refused(queue_record_failure());
            }
            RecordSave::Unsynced => {
                self.pause_unsynced_queue(id);
                false
            }
        };
        self.note(Kind::Prompt, Some(id), word);
        let _ = self.apply(id, steps).await;
        if advance && durable {
            let steps = self
                .threads
                .get_mut(&id)
                .map_or_else(Vec::new, Thread::next_queued);
            let _ = self.apply(id, steps).await;
        }
        Outcome::Ok
    }

    pub(in super::super) fn queue_dispatch_blocked(&mut self, id: Uuid, line: &str) {
        let Some(thread) = self.threads.get_mut(&id) else {
            return;
        };
        let mut steps = thread.held_back(line);
        if steps.is_empty() {
            thread.not_sent(true);
            steps.push(Step::Change(Change::Said {
                event: DriveEvent::Notice {
                    text: "Anima could not save its record, so the queued prompt did not go."
                        .into(),
                },
            }));
        }
        for step in steps {
            self.own_step(id, step, None);
        }
    }

    pub(in crate::threads::runner) fn queue_has_room(&self) -> bool {
        self.threads
            .values()
            .filter(|thread| thread.has_retained_queue())
            .count()
            <= QUEUED_THREADS
            && self
                .threads
                .values()
                .map(Thread::queue_wire_bytes)
                .sum::<usize>()
                <= QUEUE_WIRE_BUDGET
    }

    fn pause_unsynced_queue(&mut self, id: Uuid) {
        if let Some(thread) = self.threads.get_mut(&id) {
            thread.stall();
        }
        self.own_step(id, Step::Change(Change::Said {
            event: DriveEvent::Notice {
                text: "Queue changes are visible but storage could not confirm them. The queue is paused.".into(),
            },
        }), None);
    }

    fn restore_waiting_queue(&mut self, id: Uuid, previous: Vec<Queued>) {
        if let Some(thread) = self.threads.get_mut(&id) {
            thread.row.queued = previous;
        }
    }

    /// A queued prompt now: it leaves the queue and goes as a prompt of the person does. When
    /// it does not go, it waits again, first in the queue, with its ID.
    pub(in crate::threads::runner) async fn send_queued(
        &mut self,
        id: Uuid,
        queued: Uuid,
        back: Caller,
    ) -> Result<(), Refusal> {
        let thread = self.threads.get_mut(&id).ok_or(Refusal::UnknownThread)?;
        let previous = thread.row.queued.clone();
        let (text, step) = thread.take_queued(queued)?;
        let saved = self.save_record();
        if !matches!(saved, RecordSave::Synced) {
            if let Some(thread) = self.threads.get_mut(&id) {
                thread.finish_queued_dispatch(queued);
                thread.stall();
            }
            self.restore_waiting_queue(id, previous);
            if matches!(saved, RecordSave::Unsynced) {
                self.save();
            }
            return Err(queue_record_failure());
        }
        let _ = self.apply(id, vec![step]).await;
        let send = Action::Send {
            thread: id,
            text,
            attachments: Vec::new(),
            skills: Vec::new(),
        };
        let went = self.send(send, back, Sender::Queue(queued)).await;
        if went.is_err() {
            self.queued_back(id, queued).await;
        }
        went
    }

    /// A prompt that the queue sent by itself waits for the holder to take its last line.
    pub(in super::super) fn queued_went(
        &mut self,
        thread: Uuid,
        queued: Queued,
        line: Option<u64>,
    ) {
        if let Some(line) = line {
            let prompt = SentPrompt::queued(thread, queued);
            self.waits
                .insert(line, self.link.origin(), Waits::Send(prompt));
        }
    }

    /// A prompt of the queue that did not go waits again, first in the queue.
    pub(in super::super) async fn queued_back(&mut self, id: Uuid, queued: Uuid) {
        let Some(step) = self
            .threads
            .get_mut(&id)
            .and_then(|thread| thread.put_back(queued))
        else {
            return;
        };
        let notice = Step::Change(Change::Said {
            event: DriveEvent::Notice {
                text: "A prompt of the queue did not reach the program: it waits first in the queue, and the queue goes on when you send.".to_owned(),
            },
        });
        self.save();
        let _ = self.apply(id, vec![step, notice]).await;
    }
}

fn edit_queue(thread: &mut Thread, action: Action) -> Result<(Vec<Step>, &'static str), Refusal> {
    match action {
        Action::Queue { text, .. } => thread
            .queue(Uuid::now_v7(), text)
            .map(|steps| (steps, "queued")),
        Action::Requeue { queued, text, .. } => thread
            .requeue(queued, text)
            .map(|steps| (steps, "requeued")),
        Action::Unqueue { queued, .. } => thread
            .unqueue(queued)
            .map(|(_, step)| (vec![step], "unqueued")),
        _ => Err(Refusal::BadValue),
    }
}

pub(super) fn queue_record_failure() -> Refusal {
    Refusal::CannotChange {
        said: "Anima could not save the queue. Check the runner's storage before trying again."
            .into(),
    }
}

const fn refused(why: Refusal) -> Outcome {
    Outcome::Refused { why }
}
