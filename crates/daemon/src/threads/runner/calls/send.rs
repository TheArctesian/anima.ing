//! The call `send`: a prompt to a thread, with the files that the person attached for it (TH111)
//! and the skills that the person chose for it (TH117).

use agent_threads::control::{Action, Outcome, Queued, Refusal};
use agent_threads::drive::{Program, Prompt};
use uuid::Uuid;

use super::super::holder_events::taken;
use super::super::log::Kind;
use super::super::socket::Caller;
use super::super::thread::{Shown, Step, Thread};
use super::super::{Runner, Waits};
use crate::threads::wire::Outcome as HolderOutcome;

/// The most bytes of the words and the images of one line to a program: a frame to the holder
/// holds at most 32 MiB.
const MOST_LINE_BYTES: usize = 24 * 1024 * 1024;

/// Who sends a prompt.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::threads::runner) enum Sender {
    /// The person, from a client.
    Person,
    /// A process of an agent: its prompt does not start a stopped queue (TH109), and it cannot
    /// take files, which only the person attaches.
    Agent,
    /// The person, with a prompt of the queue: it goes back to the queue when it does not go.
    Queue(Uuid),
}

impl Sender {
    pub(super) const fn from_person(person: bool) -> Self {
        if person { Self::Person } else { Self::Agent }
    }
}

/// A prompt whose last line waits for the holder.
#[derive(Debug)]
pub struct SentPrompt {
    thread: Uuid,
    /// The call that waits for the answer; none for a prompt that the queue sent by itself.
    pub back: Option<Caller>,
    shown: Shown,
    /// The files of the prompt, which wait again when the holder does not take the line.
    files: Vec<Uuid>,
    /// The prompt of the queue that this is, which waits again when the holder does not take
    /// the line.
    queued: Option<Uuid>,
    /// The prompt counted as a turn of its own: it does not when the holder refuses it.
    counted: bool,
}

impl SentPrompt {
    /// A prompt that the queue sent by itself, as its next turn.
    pub(in super::super) fn queued(thread: Uuid, queued: Queued) -> Self {
        Self {
            thread,
            back: None,
            shown: Shown {
                text: queued.text,
                ..Shown::default()
            },
            files: Vec::new(),
            queued: Some(queued.id),
            counted: true,
        }
    }
}

impl Runner {
    pub(in crate::threads::runner) fn expect_queued_write(
        &mut self,
        id: Uuid,
        queued: Option<Uuid>,
        line: &mut String,
    ) {
        if let Some(queued) = queued
            && let Some(thread) = self.threads.get_mut(&id)
            && thread.program() != Program::ClaudeCode
        {
            thread.expect_queue_receipt(queued, line);
        }
    }

    /// A prompt. The client gets its answer when the holder took the line.
    pub(in crate::threads::runner) async fn send(
        &mut self,
        action: Action,
        back: Caller,
        sender: Sender,
    ) -> Result<(), Refusal> {
        let person = sender != Sender::Agent;
        let Action::Send {
            thread: id,
            text,
            attachments,
            skills,
        } = action
        else {
            return Err(Refusal::BadValue);
        };
        let has_more = !attachments.is_empty() || !skills.is_empty();
        if !person && has_more {
            return Err(Refusal::FromAnAgent);
        }
        self.threads
            .get(&id)
            .ok_or(Refusal::UnknownThread)?
            .takes(&skills)?;
        let mut prompt = self.prompt_of(id, text, &attachments)?;
        prompt.skills = skills;
        let (lines, counted) = match self.lines_for(id, &prompt, sender) {
            Ok(went) => went,
            Err(why) => {
                self.attached.restore(id, &attachments);
                return Err(why);
            }
        };
        let shown = Shown::of(&prompt);
        let steps = lines.into_iter().map(Step::Write).collect();
        match self.apply(id, steps).await {
            Err(_) => {
                self.attached.restore(id, &attachments);
                Err(Refusal::Holder)
            }
            Ok(Some(command)) => {
                let waits = Waits::Send(SentPrompt {
                    thread: id,
                    back: Some(back),
                    shown,
                    files: attachments,
                    queued: match sender {
                        Sender::Queue(queued) => Some(queued),
                        Sender::Person | Sender::Agent => None,
                    },
                    counted,
                });
                self.waits.insert(command, self.link.origin(), waits);
                Ok(())
            }
            // A Codex prompt that waits in the thread for its ID: it is the thread's now.
            Ok(None) => {
                self.attached.settle(&attachments);
                self.note(Kind::Prompt, Some(id), "sent");
                let _ = self.apply(id, Thread::sent(&shown)).await;
                back.answer(Outcome::Ok);
                Ok(())
            }
        }
    }

    /// A prompt with its files, taken from where they wait. A refusal leaves the files waiting
    /// for a later prompt.
    fn prompt_of(&mut self, id: Uuid, text: String, files: &[Uuid]) -> Result<Prompt, Refusal> {
        let thread = self.threads.get(&id).ok_or(Refusal::UnknownThread)?;
        thread.can_take_a_prompt()?;
        if self.git.restoring(id) {
            return Err(Refusal::CannotChange {
                said: "Wait for this worktree’s file restore to finish before sending.".into(),
            });
        }
        let program = thread.program();
        let attachments = self.attached.take(id, files, program)?;
        let prompt = Prompt {
            text,
            attachments,
            skills: Vec::new(),
        };
        // The text is written twice escaped at worst: in the line, and in the frame to the holder.
        let inline: usize = prompt
            .attachments
            .iter()
            .filter_map(|file| file.kind.inline())
            .map(str::len)
            .sum();
        if prompt.text.len() * 2 + inline > MOST_LINE_BYTES {
            self.attached.restore(id, files);
            return Err(Refusal::TooLarge {
                said: "The prompt with its images is too large for one line: send fewer images with it.".to_owned(),
            });
        }
        Ok(prompt)
    }

    /// The lines of a prompt to its thread, and whether it counted as a turn of its own.
    fn lines_for(
        &mut self,
        id: Uuid,
        prompt: &Prompt,
        sender: Sender,
    ) -> Result<(Vec<String>, bool), Refusal> {
        let thread = self.threads.get_mut(&id).ok_or(Refusal::UnknownThread)?;
        if sender == Sender::Agent
            && (thread.row.lineage.is_some() || thread.row.writable_fork.is_some())
        {
            return Err(Refusal::FromAnAgent);
        }
        let before = thread.turns_waiting();
        let mut lines = thread.send(prompt, sender != Sender::Agent)?;
        let durable_receipt = match (sender, lines.last_mut()) {
            (Sender::Queue(queued), Some(line)) => thread.expect_queue_receipt(queued, line),
            _ => false,
        };
        let counted = thread.turns_waiting() > before;
        if durable_receipt && !self.written() {
            if let Some(thread) = self.threads.get_mut(&id) {
                thread.not_sent(counted);
            }
            return Err(super::queue::queue_record_failure());
        }
        Ok((lines, counted))
    }

    /// The holder answered a prompt: it is shown as sent, or refused, and its files and its
    /// place in the queue follow; gives the thread and the answer for the client.
    pub(in super::super) async fn prompt_answered(
        &mut self,
        prompt: &SentPrompt,
        outcome: &HolderOutcome,
    ) -> (Uuid, Outcome) {
        let thread = prompt.thread;
        let result = self.sent(prompt, outcome).await;
        self.files_went(thread, &prompt.files, &result);
        if matches!(result, Outcome::Refused { .. }) {
            // A prompt that did not go leaves no turn to wait for: the queue may go on, but not
            // with the refused prompt of the queue itself, which waits for the person.
            let next = self.threads.get_mut(&thread).map(|waiting| {
                waiting.not_sent(prompt.counted);
                if prompt.queued.is_none() {
                    waiting.next_queued()
                } else {
                    Vec::new()
                }
            });
            let _ = self.apply(thread, next.unwrap_or_default()).await;
            if let Some(queued) = prompt.queued {
                self.queued_back(thread, queued).await;
            }
        }
        (thread, result)
    }

    /// The holder answered a prompt: it is shown as sent, or refused.
    async fn sent(&mut self, prompt: &SentPrompt, outcome: &HolderOutcome) -> Outcome {
        let id = prompt.thread;
        if let Some(why) = taken(outcome) {
            return Outcome::Refused { why };
        }
        self.note(Kind::Prompt, Some(id), "sent");
        let steps = self.threads.get_mut(&id).map_or_else(Vec::new, |thread| {
            thread.sent_to(&prompt.shown, prompt.queued)
        });
        let _ = self.apply(id, steps).await;
        self.save();
        Outcome::Ok
    }

    /// The files of a prompt stay where the program reads them when it went, and wait again
    /// when it was refused.
    fn files_went(&mut self, thread: Uuid, files: &[Uuid], result: &Outcome) {
        if matches!(result, Outcome::Refused { .. }) {
            self.attached.restore(thread, files);
        } else {
            self.attached.settle(files);
        }
    }
}
