//! Read one work input in a zeroized buffer outside the journal. On a Mac only the secret of a job
//! of the work route (task W4-mac) and the files of an application (task H62) are read.
#[cfg(target_os = "linux")]
use agent_threads::managed::workspace::CheckoutRequest;
use anima_applications_wire::{MAX_COMPOSE_BYTES, MAX_ENVIRONMENT_BYTES};
use chrono::{DateTime, Utc};
#[cfg(target_os = "linux")]
use daemon_core::{
    source_jobs::{MAX_CHECKOUT_TOKEN_BYTES, valid_checkout_token},
    wire::REPOSITORY_TOKEN,
};
use daemon_core::{
    wire::{COMPOSE_FILE, DaemonToken, ENVIRONMENT_FILE, Held, SecretRequest},
    work::socket::{MAX_SECRET_BYTES, Purpose},
};
use serde::Deserialize;
use zeroize::Zeroizing;

use crate::hub::{
    Call, HubClient,
    answer::{Answer, Cause},
    json,
};

#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub(crate) struct ReleasedSecret {
    #[serde(deserialize_with = "secret")]
    value: Zeroizing<String>,
    expires_at: DateTime<Utc>,
}

impl ReleasedSecret {
    pub(crate) fn live(&self) -> bool {
        self.expires_at > Utc::now()
    }

    pub(crate) fn bytes(&self) -> &[u8] {
        self.value.as_bytes()
    }

    #[cfg(target_os = "linux")]
    pub(crate) const fn expires_at(&self) -> DateTime<Utc> {
        self.expires_at
    }
}

fn secret<'de, D: serde::Deserializer<'de>>(input: D) -> Result<Zeroizing<String>, D::Error> {
    String::deserialize(input).map(Zeroizing::new)
}

#[cfg(target_os = "linux")]
impl HubClient {
    pub(crate) async fn workspace_checkout_token(
        &self,
        token: &DaemonToken,
        request: &CheckoutRequest,
    ) -> Option<ReleasedSecret> {
        let call = Call {
            route: "daemon/v3/workspaces/checkout",
            bearer: Some(token),
            body: json(request),
            response_limit: crate::hub::body::LIMIT,
            ok: &[200],
        };
        match self.one_secret(call, MAX_CHECKOUT_TOKEN_BYTES).await {
            Answer::Accepted(value) if valid_checkout_token(value.bytes()) => Some(value),
            _ => None,
        }
    }

    pub(crate) async fn checkout_token(
        &self,
        token: &DaemonToken,
        item: Held,
    ) -> Option<ReleasedSecret> {
        match self
            .work_secret(token, item, (REPOSITORY_TOKEN, MAX_CHECKOUT_TOKEN_BYTES))
            .await
        {
            Answer::Accepted(value) if valid_checkout_token(value.bytes()) => Some(value),
            _ => None,
        }
    }
}

impl HubClient {
    pub(crate) async fn apply_file(
        &self,
        token: &DaemonToken,
        item: Held,
        purpose: &'static str,
    ) -> Answer<ReleasedSecret> {
        let limit = match purpose {
            COMPOSE_FILE => MAX_COMPOSE_BYTES,
            ENVIRONMENT_FILE => MAX_ENVIRONMENT_BYTES,
            _ => return Answer::Failed(Cause::Unreadable),
        };
        self.work_secret(token, item, (purpose, limit)).await
    }

    /// The value of one secret of a job of the work route (K10 Section 8), after its isolation
    /// exists.
    pub(crate) async fn job_secret(
        &self,
        token: &DaemonToken,
        item: Held,
        purpose: Purpose,
    ) -> Answer<ReleasedSecret> {
        self.work_secret(token, item, (purpose.as_str(), MAX_SECRET_BYTES))
            .await
    }

    async fn work_secret(
        &self,
        token: &DaemonToken,
        item: Held,
        (purpose, limit): (&'static str, usize),
    ) -> Answer<ReleasedSecret> {
        let call = Call {
            route: "work/v1/secret",
            bearer: Some(token),
            body: json(&SecretRequest {
                id: item.id,
                attempt: item.attempt,
                purpose: purpose.to_owned(),
            }),
            response_limit: secret_response_limit(limit),
            ok: &[200],
        };
        match purpose {
            COMPOSE_FILE | ENVIRONMENT_FILE => {
                self.post(call, |_, bytes| read_secret(bytes, limit)).await
            }
            _ => self.one_secret(call, limit).await,
        }
    }

    async fn one_secret(&self, call: Call<'_>, limit: usize) -> Answer<ReleasedSecret> {
        // Provider credentials arrive only over the enrolled HTTPS connection.
        if self.local.is_some() {
            return Answer::Failed(Cause::Unreadable);
        }
        self.post_http(call, secret_response_limit(limit) + 1, |_, bytes| {
            read_secret(bytes, limit)
        })
        .await
    }
}

const fn secret_response_limit(limit: usize) -> usize {
    6 * limit + 128
}

fn read_secret(bytes: &[u8], limit: usize) -> Option<ReleasedSecret> {
    if bytes.len() > secret_response_limit(limit) {
        return None;
    }
    let released: ReleasedSecret = serde_json::from_slice(bytes).ok()?;
    (released.live() && released.bytes().len() <= limit).then_some(released)
}

#[cfg(all(test, target_os = "linux"))]
mod tests {
    use std::{
        fs,
        os::unix::fs::PermissionsExt as _,
        sync::{Arc, Mutex},
        time::Duration,
    };

    use axum::{Json, Router, routing::post};
    use chrono::TimeDelta;
    use serde_json::json;
    use tokio::net::UnixListener;
    use uuid::Uuid;

    use super::*;

    #[tokio::test]
    async fn the_private_link_delivers_application_files_without_requesting_checkout_credentials() {
        let directory = tempfile::tempdir().unwrap();
        fs::set_permissions(directory.path(), fs::Permissions::from_mode(0o700)).unwrap();
        let socket = directory.path().join("link.sock");
        let listener = UnixListener::bind(&socket).unwrap();
        let requests = Arc::new(Mutex::new(Vec::new()));
        let observed = requests.clone();
        let app = Router::new().route(
            "/work/v1/secret",
            post(move |Json(request): Json<SecretRequest>| {
                observed.lock().unwrap().push(request.purpose.clone());
                async move {
                    Json(json!({
                        "value": request.purpose,
                        "expiresAt": Utc::now() + TimeDelta::seconds(90),
                    }))
                }
            }),
        );
        let server = tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
        let hub = HubClient::over_link(&socket, Duration::from_secs(5)).unwrap();
        let token = DaemonToken::from_random([24; 32]);
        let item = Held {
            id: Uuid::now_v7(),
            attempt: 1,
        };
        for purpose in [COMPOSE_FILE, ENVIRONMENT_FILE] {
            let Answer::Accepted(file) = hub.apply_file(&token, item, purpose).await else {
                panic!("the peer-checked socket did not deliver {purpose}");
            };
            assert_eq!(file.bytes(), purpose.as_bytes());
        }
        assert!(hub.checkout_token(&token, item).await.is_none());
        assert_eq!(*requests.lock().unwrap(), [COMPOSE_FILE, ENVIRONMENT_FILE]);
        server.abort();
    }
}
