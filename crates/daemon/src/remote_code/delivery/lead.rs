//! The calls of the lead of a workstream, sent on to the hub and never read (K10 Section 6.5 E).

use std::time::Duration;

use agent_threads::lead::LeadCall;
use serde::Deserialize;
use serde_json::{Map, Value, json};
use uuid::Uuid;

use super::{Answer, Cause, Delivery, RefusalCode, retry_lock};

/// The wait before the one repeat of a call that got no answer or that the hub had no room for.
const AGAIN: Duration = Duration::from_secs(1);

/// The answer of the hub to one call. It holds words for an agent, so it has no `Debug`.
pub(crate) enum LeadReply {
    /// The result of `tools/list`.
    Tools(Value),
    Said {
        content: String,
        refused: bool,
    },
}

impl LeadReply {
    /// The answer to `call`; `None` for JSON that is not the answer to such a call.
    pub(crate) fn read(call: &LeadCall, body: &[u8]) -> Option<Self> {
        #[derive(Deserialize)]
        struct Listed {
            tools: Vec<Map<String, Value>>,
        }
        #[derive(Deserialize)]
        struct Said {
            content: String,
            refused: bool,
        }
        match call {
            LeadCall::List => {
                let Listed { tools } = serde_json::from_slice(body).ok()?;
                Some(Self::Tools(json!({ "tools": tools })))
            }
            LeadCall::Tool { .. } => {
                let Said { content, refused } = serde_json::from_slice(body).ok()?;
                Some(Self::Said { content, refused })
            }
        }
    }
}

impl Delivery {
    /// Sends `call` of the lead that runs in `thread`, and sends it once more when no answer came
    /// or the hub was too busy (503): the hub does a repeat only once. `NOT_HOLDER`, with nothing sent, for a thread that this
    /// enrolment did not launch as a lead, so that no call goes to a different hub.
    pub(crate) async fn lead_call(&self, thread: Uuid, call: &LeadCall) -> Answer<LeadReply> {
        let launched = retry_lock(|| {
            self.store
                .enrolled_reservations(self.config.device, &self.config.hub)
        });
        let Ok(launched) = launched.await else {
            return Answer::Failed(Cause::Unreadable);
        };
        let leads = launched
            .iter()
            .any(|saved| saved.request().runner == thread && saved.parameters().tools.is_some());
        if !leads {
            return Answer::Refused(RefusalCode::NotHolder);
        }
        let from = (self.config.device, thread);
        let token = &self.credential.token;
        let first = self.hub.thread_tools(token, from, call).await;
        let again = matches!(
            first,
            Answer::Failed(
                Cause::Network | Cause::Timeout | Cause::LinkUnchecked | Cause::Status(503)
            ) | Answer::Refused(RefusalCode::Unavailable)
        );
        if !again {
            return self.observed(first);
        }
        tokio::time::sleep(AGAIN).await;
        self.observed(self.hub.thread_tools(token, from, call).await)
    }
}

#[cfg(test)]
impl Delivery {
    /// The enrolment of `config` in `home`, whose hub answers at `url` for the test.
    pub(crate) fn at(
        home: &super::Home,
        config: super::Config,
        url: &str,
        limit: Duration,
    ) -> Self {
        let client = || super::HubClient::new(url.parse().unwrap(), limit).unwrap();
        Self {
            hub: client(),
            commands: client(),
            credential: super::Credential {
                token: daemon_core::wire::DaemonToken::from_random([7; 32]),
                expires_at: chrono::Utc::now() + chrono::TimeDelta::days(1),
                hub: config.hub.clone(),
            },
            store: super::Store::at(home),
            config,
        }
    }
}
