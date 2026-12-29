//! Upload the redacted sequence and its matching controls with stable revisions.
use super::{Answer, Change, DispatchRequest, Duration, Runner, Session, Target, Utc};
use crate::remote_code::{
    command::{Action, Offer},
    wire::ControlUpload,
};
use daemon_core::wire::{ThreadEntry, ThreadUpload};
impl Session {
    pub(super) fn offer(&self) -> Offer {
        let process = self.summary.runner_id.to_string();
        let mut actions = vec![Action::Stop];
        if !self.busy && self.open.is_empty() {
            actions.push(Action::Prompt);
        }
        // The IDs are UUIDs of version 7, so the oldest request comes first.
        let requests =
            agent_threads::offer::requests(self.open.iter().map(|(id, r)| (id.to_string(), r)));
        if !requests.is_empty() {
            actions.push(Action::Answer);
        }
        Offer {
            process: process.clone(),
            revision: self.summary.revision.unsigned_abs(),
            actions,
            stop_targets: vec![Target::End { process }],
            requests,
        }
    }
    pub(super) async fn publish(
        &mut self,
        r: &Runner,
        d: &DispatchRequest,
        change: Change,
    ) -> Option<()> {
        let Some(content) = crate::runtime::thread_content::content(change) else {
            return Some(());
        };
        self.seq += 1;
        self.summary.revision += 1;
        self.summary.activity_at = Utc::now();
        if self.summary.state != "stopped" {
            self.summary.state = if !self.open.is_empty() {
                "needs_you"
            } else if self.busy {
                "working"
            } else {
                "idle"
            }
            .into();
        }
        let upload = ThreadUpload {
            device: d.device,
            summary: self.summary.clone(),
            entries: vec![ThreadEntry {
                sequence: self.seq,
                content,
            }],
        };
        for delay in [0, 1, 3] {
            tokio::time::sleep(Duration::from_secs(delay)).await;
            if let Answer::Accepted(receipt) =
                r.hub.upload_thread(&r.credential.token, &upload).await
                && receipt.last_sequence >= self.seq
            {
                if self.summary.state == "stopped" {
                    return Some(());
                }
                let offer = self.offer();
                let control = ControlUpload {
                    device: d.device,
                    launch: d.launch,
                    runner: d.runner,
                    offer: &offer,
                };
                if matches!(
                    r.hub
                        .upload_thread_control(&r.credential.token, &control)
                        .await,
                    Answer::Accepted(())
                ) {
                    return Some(());
                }
            }
        }
        None
    }
}
