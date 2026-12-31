use agent_threads::control::{Outcome, Refusal, Reply};
use uuid::Uuid;

use crate::remote_code::{
    Store,
    command::{
        Admission, Cause, Consumption, Delivered, LiveControl, Payload, Receipt, ReceiptOutcome,
        Target,
    },
};

use super::{
    super::{Runner, calls::answer::Answering, socket},
    polling::enrolled,
};

impl Runner {
    pub(super) fn remote_controls(&self) {
        let home = self.remote_home();
        let store = Store::at(&home);
        let Some(policy) = self.remote_policy(&home) else {
            return;
        };
        for (id, (request, process)) in &self.remote.live {
            let Some(thread) = self.threads.get(id) else {
                continue;
            };
            if !policy.publishable(&thread.row.folder) {
                continue;
            }
            let mut offer = thread.remote_offer(process);
            if offer.actions.is_empty()
                || store.revise_control(request, process, &mut offer).is_err()
            {
                continue;
            }
            let request = *request;
            let home = home.clone();
            tokio::spawn(async move {
                if let Some(delivery) = enrolled(home).await {
                    let _ = delivery.control(&request, &offer).await;
                }
            });
        }
    }

    pub(super) async fn remote_commands(
        &mut self,
        mut commands: Vec<Delivered>,
        enrollment: &crate::config::Config,
    ) {
        commands.sort_by_key(|row| !row.payload.is_stop());
        let home = self.remote_home();
        let store = Store::at(&home);
        let mut stops = Vec::<&Delivered>::new();
        for command in &commands {
            if matches!(command.payload, Payload::Prompt { .. })
                && let Some(stop) = stops.iter().find(|stop| stop.thread == command.thread)
                && let Ok(Consumption::Settled(receipt)) = store.cancel_prompt(stop, command)
            {
                self.remote_receipt(receipt, enrollment);
                continue;
            }
            match self.admit_remote(&store, command, enrollment) {
                Ok(Admission::Effect(ticket)) => {
                    if command.payload.is_stop() {
                        stops.push(command);
                    }
                    let (back, response) = socket::internal_caller();
                    self.apply_remote(command, back).await;
                    let home = home.clone();
                    tokio::spawn(settled(home, ticket, (response, enrollment.clone())));
                }
                Ok(Admission::Existing(Consumption::Settled(receipt))) => {
                    self.remote_receipt(receipt, enrollment);
                }
                _ => {}
            }
        }
    }

    fn admit_remote(
        &self,
        store: &Store,
        command: &Delivered,
        enrollment: &crate::config::Config,
    ) -> Result<Admission, crate::remote_code::StoreError> {
        if matches!(command.payload, Payload::StopTree) {
            return store.admit_tree(command, enrollment, self.stoppable(command.thread));
        }
        let eligible = self
            .remote
            .live
            .get(&command.thread)
            .zip(self.threads.get(&command.thread))
            .filter(|((request, _), _)| {
                request.launch == command.launch && request.device == command.owner.device
            });
        let Some(((request, process), thread)) = eligible else {
            return store.admit(command, None);
        };
        let home = self.remote_home();
        if !store
            .reservation(request)
            .is_ok_and(|saved| saved.enrolled_at(enrollment.device, &enrollment.hub))
        {
            return store.admit(command, None);
        }
        let Some(policy) = self.remote_policy(&home) else {
            return store.admit(command, None);
        };
        let mut offer = thread.remote_offer(process);
        let publishable = policy.publishable(&thread.row.folder);
        // A changed local offer gets a new revision before applying any remote action.
        if publishable && store.reservation(request)?.publication_open() {
            store.revise_control(request, process, &mut offer)?;
        }
        let live = LiveControl {
            process,
            offer: &offer,
            mode: thread.row.mode,
            ceiling: policy.ceiling(),
            threads_on: policy.starts_enabled(),
            folder_permitted: policy.permitted_folder(&thread.row.folder),
            publishable,
        };
        store.admit(command, Some(&live))
    }

    /// Whether the hub may end `thread`, which can have ended before.
    fn stoppable(&self, thread: Uuid) -> Result<(), Cause> {
        let known = self.threads.get(&thread).ok_or(Cause::ThreadUnknown)?;
        self.remote_policy(&self.remote_home())
            .filter(|policy| policy.publishable(&known.row.folder))
            .map(|_| ())
            .ok_or(Cause::FolderNotPermitted)
    }

    async fn apply_remote(&mut self, command: &Delivered, back: socket::Caller) {
        let thread = command.thread;
        let outcome = match &command.payload {
            Payload::Prompt { prompt, files } => {
                self.send_remote(command, (prompt, *files), back.clone())
                    .await
            }
            Payload::Answer {
                request, answer, ..
            } => {
                self.answer_remote((thread, request), answer, back.clone())
                    .await
            }
            Payload::StopTree => {
                self.stop_tree(thread, back.clone()).await;
                Ok(())
            }
            Payload::Stop {
                target: Target::End { .. },
            } => self.stop(thread, back.clone()).await,
            Payload::Stop {
                target: Target::Interrupt { .. },
            } => {
                let outcome = self.interrupt(thread).await;
                back.answer(outcome);
                Ok(())
            }
        };
        if let Err(why) = outcome {
            back.answer(Outcome::Refused { why });
        }
    }

    async fn answer_remote(
        &mut self,
        (thread, request): (Uuid, &str),
        answer: &agent_threads::offer::Answer,
        back: socket::Caller,
    ) -> Result<(), Refusal> {
        let request = Uuid::parse_str(request).map_err(|_| Refusal::RequestGone)?;
        let answer = self
            .threads
            .get(&thread)
            .and_then(|live| live.remote_answer(request, answer))
            .ok_or(Refusal::RequestGone)?;
        self.answer(Answering { thread, request }, &answer, back)
            .await
    }

    fn remote_receipt(&self, receipt: Receipt, enrollment: &crate::config::Config) {
        tokio::spawn(report(self.remote_home(), receipt, enrollment.clone()));
    }
}

fn observed(result: &Outcome) -> Option<ReceiptOutcome> {
    let cause = match result {
        Outcome::Ok | Outcome::Stopped { all_ended: true } => {
            return Some(ReceiptOutcome::Recorded { cause: () });
        }
        Outcome::Refused {
            why: Refusal::CannotAttach { .. },
        } => Cause::FilesUnavailable,
        Outcome::Refused {
            why: Refusal::RequestGone,
        } => Cause::RequestResolved,
        Outcome::Refused {
            why: Refusal::AnswerDoesNotFit,
        } => Cause::InvalidAnswer,
        Outcome::Refused {
            why: Refusal::NotRunning | Refusal::UnknownThread,
        } => Cause::ThreadEnded,
        _ => return None,
    };
    Some(ReceiptOutcome::Refused { cause })
}

async fn report(
    home: crate::config::home::Home,
    receipt: Receipt,
    enrollment: crate::config::Config,
) {
    if let Some(delivery) = enrolled(home).await
        && delivery.config().device == enrollment.device
        && delivery.config().hub == enrollment.hub
    {
        let _ = delivery.receipt(&receipt).await;
    }
}

async fn settled(
    home: crate::config::home::Home,
    ticket: crate::remote_code::command::Admitted,
    (response, enrollment): (tokio::sync::mpsc::Receiver<String>, crate::config::Config),
) {
    let Some(outcome) = acknowledged(response).await else {
        return;
    };
    if let Ok(receipt) = Store::at(&home).finish(ticket, outcome) {
        report(home, receipt, enrollment).await;
    }
}

async fn acknowledged(mut response: tokio::sync::mpsc::Receiver<String>) -> Option<ReceiptOutcome> {
    // The holder owns completion. A local timer must not discard an acknowledgement
    // after the provider effect; dropping the caller still closes this wait.
    let reply = response.recv().await?;
    let Ok(Reply::Done { result, .. }) = serde_json::from_str(&reply) else {
        return None;
    };
    observed(&result)
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;

    #[test]
    fn completed_stop_has_a_terminal_receipt_but_unsettled_cleanup_does_not() {
        assert_eq!(
            observed(&Outcome::Stopped { all_ended: true }),
            Some(ReceiptOutcome::Recorded { cause: () })
        );
        assert_eq!(observed(&Outcome::Stopped { all_ended: false }), None);
    }

    #[tokio::test(start_paused = true)]
    async fn a_late_holder_acknowledgement_still_completes_the_command() {
        let (caller, response) = socket::internal_caller();
        let pending = tokio::spawn(acknowledged(response));
        tokio::task::yield_now().await;
        tokio::time::advance(Duration::from_secs(21)).await;
        tokio::task::yield_now().await;
        caller.answer(Outcome::Ok);
        assert_eq!(
            pending.await.unwrap(),
            Some(ReceiptOutcome::Recorded { cause: () })
        );
        let (caller, response) = socket::internal_caller();
        drop(caller);
        assert_eq!(acknowledged(response).await, None);
    }
}
