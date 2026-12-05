use daemon_core::wire::{Reported, WorkState};
use serde_json::json;

use crate::remote_code::wire::EvidenceOutcome;

use super::{Answer, Cause, Delivery, DispatchRequest, Home, retry_lock};

impl Delivery {
    /// Reports the existing launch in order. The caller reconciles a lost holder with evidence
    /// from the original launch.
    pub(crate) async fn report_started(
        &self,
        home: &Home,
        request: &DispatchRequest,
        allowed: impl Fn() -> bool,
    ) -> Answer<Reported> {
        let Ok(saved) = retry_lock(|| self.checked_reservation(request)).await else {
            return Answer::Failed(Cause::Unreadable);
        };
        let Some(started) = saved.evidence() else {
            return Answer::Failed(Cause::Unreadable);
        };
        let EvidenceOutcome::Created { thread, .. } = started.outcome else {
            return Answer::Failed(Cause::Unreadable);
        };
        if !self.remains_enrolled(home).await || !allowed() {
            return Answer::Failed(Cause::Unreadable);
        }
        let token = &self.credential.token;
        for state in [WorkState::Running, WorkState::Finishing] {
            let report = json!({
                "id": started.work, "attempt": started.attempt, "state": state,
                "log": null, "result": null
            });
            let result = self.observed(self.hub.report_work(token, &report).await);
            if !matches!(result, Answer::Accepted(_)) {
                return result;
            }
        }
        if !self.remains_enrolled(home).await || !allowed() {
            return Answer::Failed(Cause::Unreadable);
        }
        let report = json!({
            "id": started.work, "attempt": started.attempt, "state": WorkState::Done,
            "log": null, "result": {
                "outcome": "succeeded", "cause": null, "seconds": 0, "thread": thread,
                "cleanup": { "isolation": "none", "checkout": "none", "secrets": "none", "keychain": "none" }
            }
        });
        self.observed(self.hub.report_work(token, &report).await)
    }
}
