//! The end of a thread with each thread below it (WKS-058): the hub asks for it when the person stops
//! everything in a workstream.

use agent_threads::control::{Outcome, Refusal, Reply};
use tokio::sync::mpsc;
use uuid::Uuid;

use super::SOURCE;
use crate::threads::runner::log::Kind;
use crate::threads::runner::{Runner, socket};

impl Runner {
    /// Ends `thread` and each thread below it, and drops the starts that they still wait for. `back` hears
    /// that all ended only when the holder said so of each one. The control that the hub has of `thread` does
    /// not matter: after a new connection to the holder it is not there for a moment, and the program works on.
    pub(in crate::threads::runner) async fn stop_tree(
        &mut self,
        thread: Uuid,
        back: socket::Caller,
    ) {
        let forest = self.forest();
        let mut ending: Vec<Uuid> = (self.threads.keys().copied())
            .filter(|id| forest.below(thread, *id))
            .collect();
        let ends = |parent: Uuid| parent == thread || ending.contains(&parent);
        self.asks.call_off(ends);
        self.tree.saved.waiting.retain(|start| !ends(start.parent));
        ending.push(thread);
        let mut answers = Vec::new();
        let mut sent = true;
        for id in ending {
            let (caller, frames) = socket::internal_caller();
            match self.stop(id, caller).await {
                Ok(()) => {
                    answers.push(frames);
                    self.note_from(SOURCE, (Kind::Stop, Some(id)), "stopped with its tree");
                }
                Err(Refusal::NotRunning | Refusal::UnknownThread) => {}
                Err(_) => sent = false,
            }
        }
        // The loop of the runner reads the answers of the holder, so it must not wait for them here.
        tokio::spawn(async move {
            let mut all_ended = sent;
            for frames in answers {
                all_ended &= ended(frames).await;
            }
            back.answer(Outcome::Stopped { all_ended });
        });
    }
}

/// Whether the holder says that the program and its processes ended. A caller that goes away says no.
async fn ended(mut frames: mpsc::Receiver<String>) -> bool {
    let reply = frames.recv().await;
    let reply = reply.and_then(|frame| serde_json::from_str::<Reply>(&frame).ok());
    matches!(
        reply,
        Some(Reply::Done {
            result: Outcome::Stopped { all_ended: true }
                | Outcome::Refused {
                    why: Refusal::NotRunning | Refusal::UnknownThread
                },
            ..
        })
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn wks_058_only_the_word_of_the_holder_says_that_a_thread_ended() {
        for (outcome, said) in [
            (Outcome::Stopped { all_ended: true }, true),
            (Outcome::Stopped { all_ended: false }, false),
            (
                Outcome::Refused {
                    why: Refusal::NotRunning,
                },
                true,
            ),
            (
                Outcome::Refused {
                    why: Refusal::Holder,
                },
                false,
            ),
        ] {
            let (caller, frames) = socket::internal_caller();
            caller.answer(outcome);
            assert_eq!(ended(frames).await, said);
        }
        let (caller, frames) = socket::internal_caller();
        drop(caller);
        assert!(!ended(frames).await);
    }
}
