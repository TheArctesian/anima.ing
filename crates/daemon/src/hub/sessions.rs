//! The reads of the content of this computer's agent sessions (K8 Section 13.2, TH202): the long
//! request that waits for the reads a person asks for, and the answer to one read. The answer
//! body is content: it goes only to the hub, and nothing here logs it (LOG-007).

use daemon_core::wire::{
    DaemonToken, MAX_SESSION_CONTENT, SessionContent, SessionReads, SessionReadsPoll,
};
use uuid::Uuid;

use super::{
    Call, HubClient,
    answer::{Answer, Cause},
    json, read_json,
};

/// The route that the hub holds open for up to 25 seconds; it takes no turn of the ordinary
/// requests ([`turns`](super::turns)), so a push never waits for it.
pub(super) const READS: &str = "daemon/v1/sessions/reads";

/// Far more than four reads of an identifier of 64 bytes.
const READS_LIMIT: usize = 16 * 1024;

impl HubClient {
    /// `POST /daemon/v1/sessions/reads`: `None` when no read came while the hub held it (`204`).
    pub async fn session_reads(
        &self,
        token: &DaemonToken,
        device: Uuid,
    ) -> Answer<Option<SessionReads>> {
        let call = Call {
            route: READS,
            bearer: Some(token),
            body: json(&SessionReadsPoll { device }),
            response_limit: READS_LIMIT,
            ok: &[200, 204],
        };
        self.post(call, |status, body| match status {
            204 => Some(None),
            _ => read_json(body).map(Some),
        })
        .await
    }

    /// `POST /daemon/v1/sessions/content`: `204` when the hub took the answer or had no read
    /// waiting for it. A body past the limit of the route is not sent.
    pub async fn answer_session_read(
        &self,
        token: &DaemonToken,
        content: &SessionContent,
    ) -> Answer<()> {
        let body = json(content);
        if body.len() > MAX_SESSION_CONTENT {
            return Answer::Failed(Cause::Unreadable);
        }
        let call = Call {
            route: "daemon/v1/sessions/content",
            bearer: Some(token),
            body,
            response_limit: super::body::LIMIT,
            ok: &[204],
        };
        self.post(call, |_, _| Some(())).await
    }
}
