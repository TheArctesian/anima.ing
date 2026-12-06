//! A delegated start succeeds only after Codex acknowledges the brief's own turn request.

use std::time::{Duration, Instant};

use agent_threads::control::{Outcome, delegation::StartState};
use agent_threads::drive::MAX_LINE;
use serde_json::Value;
use sha2::{Digest as _, Sha256};
use uuid::Uuid;

use super::super::{Runner, socket::Caller};
use super::delegated::unconfirmed;
use crate::threads::wire::Action;

const BRIEF_DEADLINE: Duration = Duration::from_secs(30);

pub(in crate::threads::runner) struct FirstBrief {
    since: Instant,
    back: Caller,
    fingerprint: [u8; 32],
    request: Option<i64>,
}

impl Runner {
    pub(in crate::threads::runner) fn await_delegated_brief(
        &mut self,
        child: Uuid,
        brief: &str,
        back: &Caller,
    ) {
        let pending = FirstBrief {
            since: Instant::now(),
            back: back.clone(),
            fingerprint: Sha256::digest(brief.as_bytes()).into(),
            request: None,
        };
        self.opening_children.insert(child, pending);
    }

    pub(in crate::threads::runner) fn observe_delegated_write(&mut self, action: &Action) {
        if !self.opening_children.is_empty()
            && let Action::Write { thread, line } = action
            && let Ok(child) = Uuid::parse_str(thread)
        {
            self.wrote_delegated_brief(child, line);
        }
    }

    fn wrote_delegated_brief(&mut self, child: Uuid, line: &str) {
        let Some(pending) = self.opening_children.get_mut(&child) else {
            return;
        };
        if pending.request.is_some() || line.len() > MAX_LINE {
            return;
        }
        let Ok(frame) = serde_json::from_str::<Value>(line) else {
            return;
        };
        if frame["method"] != "turn/start" {
            return;
        }
        let Some(input) = frame["params"]["input"].as_array() else {
            return;
        };
        let [text] = input.as_slice() else {
            return;
        };
        if text["type"] == "text"
            && text["text"].as_str().is_some_and(|brief| {
                <[u8; 32]>::from(Sha256::digest(brief.as_bytes())) == pending.fingerprint
            })
        {
            pending.request = frame["id"].as_i64();
        }
    }

    pub(in crate::threads::runner) fn delegated_brief_reply(&mut self, child: Uuid, line: &str) {
        let Some(request) = self
            .opening_children
            .get(&child)
            .and_then(|pending| pending.request)
        else {
            return;
        };
        if line.len() > MAX_LINE {
            return;
        }
        let Ok(reply) = serde_json::from_str::<Value>(line) else {
            return;
        };
        if reply["id"].as_i64() != Some(request) || reply.get("method").is_some() {
            return;
        }
        if let Some(turn) = reply["result"]["turn"]["id"].as_str()
            && !turn.trim().is_empty()
            && reply.get("error").is_none()
        {
            let folder = self
                .threads
                .get(&child)
                .map(|thread| thread.row.folder.clone());
            let Some(pending) = self.opening_children.remove(&child) else {
                return;
            };
            let outcome = if let Some(folder) =
                folder.filter(|_| self.finish_child(child, StartState::Started))
            {
                Outcome::Started {
                    thread: child,
                    folder,
                }
            } else {
                Outcome::Refused {
                    why: unconfirmed(child),
                }
            };
            self.answer_call(&pending.back, Some(child), outcome);
        } else if reply.get("error").is_some() && reply.get("result").is_none() {
            // A denied input can leave a process visible. Keep the reservation so the operator
            // sees which child to inspect, and so retry never sends the brief again.
            self.delegated_brief_unconfirmed(child);
        }
    }

    pub(in crate::threads::runner) fn delegated_brief_unconfirmed(&mut self, child: Uuid) {
        if let Some(pending) = self.opening_children.remove(&child) {
            self.answer_call(
                &pending.back,
                Some(child),
                Outcome::Refused {
                    why: unconfirmed(child),
                },
            );
        }
    }

    pub(in crate::threads::runner) fn expire_delegated_briefs(&mut self) {
        let stale: Vec<_> = self
            .opening_children
            .iter()
            .filter_map(|(id, pending)| (pending.since.elapsed() >= BRIEF_DEADLINE).then_some(*id))
            .collect();
        for child in stale {
            self.delegated_brief_unconfirmed(child);
        }
    }
}
