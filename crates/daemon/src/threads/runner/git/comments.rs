//! Native review actions, bound to the same worktree and proof as Viewed marks.

use agent_threads::control::{Outcome, Refusal};
use agent_threads::git::workspace::{NewComment, ReviewAction, ReviewRequest, ReviewSend};
use sha2::{Digest as _, Sha256};
use uuid::Uuid;

use super::super::record::RecordSave;
use super::super::thread::Review;
use super::super::{Caller, Runner};
use super::review::accepted;

const MOST_PATCH_BYTES: usize = 256 * 1024;
const MOST_COMMENT_RECORD_BYTES: usize = 2 * 1024 * 1024;

impl Runner {
    pub(in crate::threads::runner) async fn workspace_comment(
        &mut self,
        request: ReviewRequest,
        back: Caller,
    ) -> Result<(), Refusal> {
        self.check_workspace_review(request.thread)?;
        let thread = request.thread;
        match request.review {
            ReviewAction::Send(send) => self.send_workspace_review(thread, send, back).await,
            action => {
                self.save_comment(thread, action)?;
                back.answer(Outcome::Ok);
                Ok(())
            }
        }
    }

    fn save_comment(&mut self, id: Uuid, action: ReviewAction) -> Result<(), Refusal> {
        let stored = self.threads.get(&id).ok_or(Refusal::UnknownThread)?;
        let mut next = stored.review.clone();
        match action {
            ReviewAction::Add(add) => {
                let digest = check_anchor(id, &add)?;
                next.add(add, digest)?;
                let cost = self.review_record_cost() - stored.review.cost() + next.cost();
                if cost > MOST_COMMENT_RECORD_BYTES {
                    return Err(refuse("The saved review comments are full."));
                }
            }
            ReviewAction::Remove { id } => next.remove_draft(id)?,
            ReviewAction::SetHandled { id, handled } => next.set_handled(id, handled)?,
            ReviewAction::Send(_) => return Err(Refusal::BadValue),
        }
        let stored = self.threads.get_mut(&id).ok_or(Refusal::UnknownThread)?;
        let before = std::mem::replace(&mut stored.review, next);
        let saved = self.save_record();
        if matches!(saved, RecordSave::Synced) && self.threads.contains_key(&id) {
            return Ok(());
        }
        if matches!(saved, RecordSave::NotInstalled)
            && let Some(stored) = self.threads.get_mut(&id)
        {
            stored.review = before;
        }
        Err(record_failure())
    }

    async fn send_workspace_review(
        &mut self,
        thread: Uuid,
        send: ReviewSend,
        back: Caller,
    ) -> Result<(), Refusal> {
        let stored = self
            .threads
            .get_mut(&thread)
            .ok_or(Refusal::UnknownThread)?;
        let id = send.id;
        if let Some(same) = stored.review.replayed(&send)? {
            if !same {
                return Err(refuse(
                    "This review send already names a different message or selection.",
                ));
            }
            if !matches!(self.save_record(), RecordSave::Synced)
                || !self
                    .threads
                    .get(&thread)
                    .is_some_and(|stored| stored.review.is_round(id))
            {
                return Err(record_failure());
            }
            back.answer(Outcome::Ok);
            return Ok(());
        }
        let before = (stored.row.queued.clone(), stored.review.clone());
        let steps = stored.queue_review(&send)?;
        if !self.queue_has_room() || self.review_record_cost() > MOST_COMMENT_RECORD_BYTES {
            self.restore_review_queue(thread, before);
            return Err(refuse(
                "The runner’s saved queues or review comments are full.",
            ));
        }
        match self.save_record() {
            RecordSave::Synced => {}
            RecordSave::NotInstalled => {
                self.restore_review_queue(thread, before);
                return Err(record_failure());
            }
            RecordSave::Unsynced => {
                let _ = self.apply(thread, steps).await;
                return Err(record_failure());
            }
        }
        let _ = self.apply(thread, steps).await;
        self.send_queued(thread, id, back).await
    }

    fn review_record_cost(&self) -> usize {
        self.threads
            .values()
            .map(|thread| thread.review.cost())
            .sum()
    }

    fn restore_review_queue(
        &mut self,
        thread: Uuid,
        previous: (Vec<agent_threads::control::Queued>, Review),
    ) {
        if let Some(stored) = self.threads.get_mut(&thread) {
            (stored.row.queued, stored.review) = previous;
        }
    }
}

fn check_anchor(thread: Uuid, add: &NewComment) -> Result<[u8; 32], Refusal> {
    if add.patch.len() > MOST_PATCH_BYTES {
        return Err(Refusal::BadValue);
    }
    let digest = accepted(thread, add.scope, &add.path, &add.proof)
        .ok_or_else(|| refuse("Refresh the diff before adding a comment."))?;
    let actual: [u8; 32] = Sha256::digest(add.patch.as_bytes()).into();
    if actual != digest {
        return Err(refuse("Refresh the diff before adding a comment."));
    }
    Ok(digest)
}

fn record_failure() -> Refusal {
    refuse("Anima could not confirm the review on disk. Refresh before trying again.")
}

fn refuse(said: &str) -> Refusal {
    Refusal::CannotChange {
        said: said.to_owned(),
    }
}
