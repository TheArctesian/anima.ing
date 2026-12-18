//! Folder replies share the signed push transport and its per-token turn.
use super::{Call, HubClient, answer::Answer, body, json, read_json};
use daemon_core::wire::{DaemonToken, PushAccepted, directory::Exchange};

impl HubClient {
    pub(crate) async fn directory(
        &self,
        token: &DaemonToken,
        body: &Exchange,
    ) -> Answer<PushAccepted> {
        self.post(
            Call {
                route: "daemon/v1/push",
                bearer: Some(token),
                body: json(body),
                ok: &[200],
                response_limit: body::LIMIT,
            },
            |_, bytes| read_json(bytes),
        )
        .await
    }
}
