//! The work routes of model work (K10 Section 2); the daemon asks, the hub never opens a connection.

#[cfg(target_os = "linux")]
use daemon_core::wire::container_follow::Accepted;
use daemon_core::wire::{Claim, DaemonToken, Reported, WorkType};
use serde::Serialize;
use serde_json::Value;

use super::answer::Answer;
use super::{Call, HubClient, json, read_json};

#[derive(Serialize)]
struct ClaimEnvelope<'a> {
    #[serde(flatten)]
    claim: &'a Claim,
    #[serde(rename = "containerFollowV1", skip_serializing_if = "Option::is_none")]
    follow: Option<bool>,
}

impl HubClient {
    /// The caller checks the item, as it knows the fixed lists.
    pub async fn claim_work(&self, token: &DaemonToken, claim: &Claim) -> Answer<Option<Value>> {
        let call = Call {
            route: "work/v1/claim",
            bearer: Some(token),
            body: json(&ClaimEnvelope {
                claim,
                follow: claim
                    .types
                    .contains(&WorkType::ContainerFollow)
                    .then_some(true),
            }),
            response_limit: super::body::LIMIT,
            ok: &[204, 200],
        };
        self.post(call, |status, body| {
            if status == 204 {
                Some(None)
            } else {
                read_json::<Value>(body).map(Some)
            }
        })
        .await
    }

    pub async fn report_work(&self, token: &DaemonToken, report: &Value) -> Answer<Reported> {
        let call = Call {
            route: "work/v1/report",
            bearer: Some(token),
            body: json(report),
            response_limit: super::body::LIMIT,
            ok: &[200],
        };
        self.post(call, |_, body| read_json(body)).await
    }

    #[cfg(target_os = "linux")]
    pub(crate) async fn report_follow(
        &self,
        token: &DaemonToken,
        report: &Value,
    ) -> Answer<Accepted> {
        let call = Call {
            route: "work/v1/report",
            bearer: Some(token),
            body: json(report),
            response_limit: super::body::LIMIT,
            ok: &[200],
        };
        self.post(call, |_, body| read_json(body)).await
    }
}

#[cfg(target_os = "linux")]
mod hosting;

#[cfg(target_os = "linux")]
pub use hosting::ApplicationStartError;

#[cfg(any(target_os = "linux", target_os = "macos"))]
mod secrets;

#[cfg(target_os = "linux")]
pub(crate) use secrets::ReleasedSecret;
