//! The work routes of model work (K10 Section 2); the daemon asks, the hub never opens a connection.

#[cfg(unix)]
use daemon_core::model_work::memory::pool;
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
    #[serde(
        rename = "applicationConfigurationV1",
        skip_serializing_if = "std::ops::Not::not"
    )]
    configuration_v1: bool,
    /// HOST-070: this daemon and its applications program can cancel an `application_apply`
    /// (K10 Section 6.4.6, version 0.13). An older hub ignores the member.
    #[serde(
        rename = "applicationApplyCancelV1",
        skip_serializing_if = "std::ops::Not::not"
    )]
    cancel_v1: bool,
    #[serde(rename = "containerFollowV1", skip_serializing_if = "Option::is_none")]
    follow: Option<bool>,
}

/// What the claim tells the hub that this daemon can do with a hosting item.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct ClaimMarks {
    /// H89: the evidence of the configuration of an apply or a way back.
    pub(crate) configuration_v1: bool,
    /// HOST-070: the cancel of an apply.
    pub(crate) cancel_v1: bool,
}

impl HubClient {
    #[cfg(unix)]
    pub(crate) async fn model_permit(&self, token: &DaemonToken) -> Option<u8> {
        let call = Call {
            route: "work/v1/model-permit",
            bearer: Some(token),
            body: json(&serde_json::json!({"version": 1})),
            response_limit: 128,
            ok: &[200, 204],
        };
        match self
            .post(call, |status, body| {
                if status == 204 {
                    Some(0)
                } else {
                    read_json::<u8>(body)
                }
            })
            .await
        {
            Answer::Accepted(share @ 1..=100) => Some(share),
            _ => None,
        }
    }

    #[cfg(unix)]
    pub(crate) async fn pool_lease(
        &self,
        token: &DaemonToken,
        offer: &pool::Offer,
    ) -> Answer<Option<pool::Lease>> {
        self.post(
            Call {
                route: pool::ROUTE,
                bearer: Some(token),
                body: json(offer),
                response_limit: 8192,
                ok: &[200, 204],
            },
            |status, body| {
                if status == 204 {
                    Some(None)
                } else {
                    read_json(body).map(Some)
                }
            },
        )
        .await
    }
    /// The caller checks the item, as it knows the fixed lists.
    pub async fn claim_work(&self, token: &DaemonToken, claim: &Claim) -> Answer<Option<Value>> {
        self.claim_work_with_configuration(token, claim, ClaimMarks::default())
            .await
    }

    pub(crate) async fn claim_work_with_configuration(
        &self,
        token: &DaemonToken,
        claim: &Claim,
        marks: ClaimMarks,
    ) -> Answer<Option<Value>> {
        let call = Call {
            route: "work/v1/claim",
            bearer: Some(token),
            body: json(&ClaimEnvelope {
                claim,
                configuration_v1: marks.configuration_v1,
                cancel_v1: marks.cancel_v1,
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

#[cfg(test)]
mod tests {
    use super::{Claim, ClaimEnvelope, json};
    use serde_json::{Value, json as value};

    #[test]
    fn h89_capability_extends_the_claim_without_changing_the_older_claim() {
        let claim: Claim = serde_json::from_value(value!({
            "device":"0190a000-0000-7000-8002-000000000101", "switch":"on", "applications":"on",
            "types":["application_apply"], "kinds":["host"], "os":"linux", "architecture":"x86_64",
            "free":{"slots":1,"memoryBytes":4096,"diskBytes":4096}, "holds":[], "unclean":false
        }))
        .expect("ordinary K10 claim");
        let legacy = json(&claim);
        let disabled = json(&ClaimEnvelope {
            claim: &claim,
            configuration_v1: false,
            cancel_v1: false,
            follow: None,
        });
        assert_eq!(*disabled, *legacy);
        let enabled = json(&ClaimEnvelope {
            claim: &claim,
            configuration_v1: true,
            cancel_v1: true,
            follow: None,
        });
        let mut advertised: Value = serde_json::from_slice(&enabled).expect("claim JSON");
        let members = advertised.as_object_mut().unwrap();
        assert_eq!(
            members.remove("applicationConfigurationV1"),
            Some(value!(true))
        );
        // HOST-070: the mark of a daemon that can cancel an apply.
        assert_eq!(
            members.remove("applicationApplyCancelV1"),
            Some(value!(true))
        );
        assert_eq!(advertised, serde_json::to_value(&claim).unwrap());
        assert_eq!(serde_json::from_slice::<Claim>(&enabled).unwrap(), claim);
    }
}
