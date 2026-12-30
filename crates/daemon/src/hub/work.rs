//! The work routes of model work (K10 Section 2); the daemon asks, the hub never opens a connection.

#[cfg(unix)]
use daemon_core::model_work::memory::pool;
#[cfg(unix)]
use daemon_core::model_work::voice::standing::Standing;
#[cfg(any(target_os = "linux", target_os = "macos"))]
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
    #[serde(rename = "containerFollowV1", skip_serializing_if = "Option::is_none")]
    follow: Option<bool>,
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

    /// The limits that the daemon keeps for the models of voice control; `None` from a hub that does not know them.
    #[cfg(unix)]
    pub(crate) async fn standing_policy(&self, token: &DaemonToken) -> Answer<Option<Standing>> {
        let call = Call {
            route: "work/v1/model-permit",
            bearer: Some(token),
            body: json(&serde_json::json!({"version": 2})),
            response_limit: 512,
            ok: &[200, 204],
        };
        self.post(call, |status, body| {
            if status == 204 {
                Some(None)
            } else {
                Standing::read(body).map(Some)
            }
        })
        .await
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
        self.claim_work_with_configuration(token, claim, false)
            .await
    }

    pub(crate) async fn claim_work_with_configuration(
        &self,
        token: &DaemonToken,
        claim: &Claim,
        configuration_v1: bool,
    ) -> Answer<Option<Value>> {
        let call = Call {
            route: "work/v1/claim",
            bearer: Some(token),
            body: json(&ClaimEnvelope {
                claim,
                configuration_v1,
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

    #[cfg(any(target_os = "linux", target_os = "macos"))]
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

#[cfg(any(target_os = "linux", target_os = "macos"))]
mod hosting;

#[cfg(any(target_os = "linux", target_os = "macos"))]
pub use hosting::ApplicationStartError;

#[cfg(any(target_os = "linux", target_os = "macos"))]
mod secrets;

#[cfg(any(target_os = "linux", target_os = "macos"))]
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
            follow: None,
        });
        assert_eq!(*disabled, *legacy);
        let enabled = json(&ClaimEnvelope {
            claim: &claim,
            configuration_v1: true,
            follow: None,
        });
        let mut advertised: Value = serde_json::from_slice(&enabled).expect("claim JSON");
        assert_eq!(
            advertised
                .as_object_mut()
                .unwrap()
                .remove("applicationConfigurationV1"),
            Some(value!(true))
        );
        assert_eq!(advertised, serde_json::to_value(&claim).unwrap());
        assert_eq!(serde_json::from_slice::<Claim>(&enabled).unwrap(), claim);
    }
}
