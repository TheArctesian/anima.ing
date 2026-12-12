//! Decode only after W7 authenticates the untouched body, then strip private data.

use axum::{http::StatusCode, response::Response};
use daemon_core::{
    device_key::KeyId,
    wire::{
        RefusalCode, WorkReport, WorkState,
        container_follow::{Accepted, Chunk},
    },
};
use serde::{Deserialize, de::IgnoredAny};
use serde_json::Value;
use sha2::{Digest, Sha256};
use uuid::Uuid;

use crate::{
    fleet::events::ClientAddr,
    work::jobs::{FollowAnswer, FollowRegistry},
};

use super::{DaemonState, Stop, failed, refusals, remote_threads::Holder};

const MEMBER: &str = "containerFollowV1";

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ClaimCapability {
    container_follow_v1: bool,
}

pub(super) fn advertised(raw: &[u8]) -> bool {
    serde_json::from_slice::<ClaimCapability>(raw)
        .is_ok_and(|capability| capability.container_follow_v1)
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Critical {
    id: Uuid,
    attempt: u32,
    state: WorkState,
    container_follow_v1: Chunk,
    log: Option<IgnoredAny>,
    result: Option<IgnoredAny>,
    progress: Option<IgnoredAny>,
}

pub(super) enum PrivateReport {
    Absent,
    Malformed,
    Chunk {
        id: Uuid,
        attempt: u32,
        chunk: Chunk,
        fingerprint: [u8; 32],
    },
}

/// The JSON Value is for ordinary routing. Only the original bytes preserve duplicate keys.
pub(super) fn from_verified_body(raw: &[u8], ordinary: &mut Value) -> PrivateReport {
    if ordinary
        .as_object_mut()
        .and_then(|map| map.remove(MEMBER))
        .is_none()
    {
        return PrivateReport::Absent;
    }
    let Ok(parsed) = serde_json::from_slice::<Critical>(raw) else {
        return PrivateReport::Malformed;
    };
    if parsed.attempt != 1
        || parsed.state != WorkState::Running
        || parsed.log.is_some()
        || parsed.result.is_some()
        || parsed.progress.is_some()
        || !parsed.container_follow_v1.valid()
    {
        return PrivateReport::Malformed;
    }
    PrivateReport::Chunk {
        id: parsed.id,
        attempt: parsed.attempt,
        chunk: parsed.container_follow_v1,
        fingerprint: Sha256::digest(raw).into(),
    }
}

pub(super) async fn receive(
    state: &DaemonState,
    holder: &Holder,
    (ordinary, private, configuration_member): (&Value, PrivateReport, bool),
    (service, signer, client): (Option<FollowRegistry>, Option<&KeyId>, ClientAddr),
) -> Result<Option<Response>, Stop> {
    let refused = |code| Stop::Refused(code, Some(holder.device));
    if matches!(private, PrivateReport::Malformed) {
        return Err(refused(RefusalCode::Malformed));
    }
    let (Some(service), Some(signer)) = (service, signer) else {
        return if matches!(private, PrivateReport::Absent) {
            Ok(None)
        } else {
            Err(refused(RefusalCode::NotHolder))
        };
    };
    let ordinary_report = if matches!(private, PrivateReport::Absent) {
        let mode = (holder.device, configuration_member);
        let Some(report) = existing(&service, ordinary, mode).await? else {
            return Ok(None);
        };
        Some(report)
    } else {
        None
    };
    let (mut tx, _) = match holder.locked(state).await {
        Ok(locked) => locked,
        Err(error) => return Ok(Some(super::remote_threads::response(&error))),
    };
    if !super::super::device_key::store::still_confirmed(&mut tx, holder.device, signer)
        .await
        .map_err(|error| failed(error.into()))?
    {
        return Err(refused(RefusalCode::NotHolder));
    }
    let authority = (holder.device, signer, client);
    let result = match private {
        PrivateReport::Chunk {
            id,
            attempt: 1,
            chunk,
            fingerprint,
        } => service
            .chunk(&mut tx, authority, (id, chunk, fingerprint))
            .await
            .map(Some),
        PrivateReport::Absent => {
            service
                .worker_ended(
                    &mut tx,
                    authority,
                    &ordinary_report.expect("ordinary report"),
                )
                .await
        }
        _ => return Err(refused(RefusalCode::Malformed)),
    }
    .map_err(|error| failed(error.into()))?;
    let Some(answer) = result else {
        return Ok(None);
    };
    tx.commit().await.map_err(|error| failed(error.into()))?;
    render(answer, holder.device).map(Some)
}

async fn existing(
    service: &FollowRegistry,
    ordinary: &Value,
    (device, configuration_member): (crate::ids::DeviceId, bool),
) -> Result<Option<WorkReport>, Stop> {
    let Ok(report) = WorkReport::deserialize(ordinary) else {
        return Ok(None);
    };
    let found = service
        .has_receipt(report.id, device)
        .await
        .map_err(|error| failed(error.into()))?;
    if found && configuration_member {
        return Err(Stop::Refused(RefusalCode::Malformed, Some(device)));
    }
    Ok(found.then_some(report))
}

fn render(answer: FollowAnswer, device: crate::ids::DeviceId) -> Result<Response, Stop> {
    let refused = |code| Stop::Refused(code, Some(device));
    match answer {
        FollowAnswer::Accepted(answer) => Ok(refusals::json(StatusCode::OK, &answer)),
        FollowAnswer::Ended => Ok(refusals::json(
            StatusCode::OK,
            &Accepted {
                next_source_sequence: 0,
                remaining_seconds: 0,
            },
        )),
        FollowAnswer::Refused => Err(refused(RefusalCode::NotHolder)),
        FollowAnswer::Malformed => Err(refused(RefusalCode::Malformed)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const HEAD: &str =
        r#"{"id":"089ca803-5115-4a50-a1cf-b96d9e245d7e","attempt":1,"state":"running""#;
    const CHUNK: &str =
        r#"{"firstSequence":1,"entries":[{"text":"synthetic-private-line","cut":false}]}"#;

    fn extract(source: &str) -> PrivateReport {
        let mut ordinary: Value = serde_json::from_str(source).unwrap();
        let result = from_verified_body(source.as_bytes(), &mut ordinary);
        assert!(ordinary.get(MEMBER).is_none());
        assert!(!ordinary.to_string().contains("synthetic-private-line"));
        result
    }

    #[test]
    fn removing_the_private_chunk_preserves_the_ordinary_view() {
        let raw = format!("{HEAD},\"{MEMBER}\":{CHUNK}}}");
        let PrivateReport::Chunk {
            id,
            attempt,
            chunk,
            fingerprint,
        } = extract(&raw)
        else {
            panic!("valid chunk was refused");
        };
        assert_eq!(id.to_string(), "089ca803-5115-4a50-a1cf-b96d9e245d7e");
        assert_eq!(attempt, 1);
        assert_eq!(chunk.first_sequence, 1);
        assert_eq!(
            fingerprint,
            <[u8; 32]>::from(Sha256::digest(raw.as_bytes()))
        );
        assert!(matches!(
            extract(&format!("{HEAD}}}")),
            PrivateReport::Absent
        ));
    }

    #[test]
    fn duplicate_or_unknown_members_and_generic_output_are_refused() {
        for source in [
            format!("{HEAD},\"attempt\":1,\"{MEMBER}\":{CHUNK}}}"),
            format!("{HEAD},\"state\":\"running\",\"{MEMBER}\":{CHUNK}}}"),
            format!("{HEAD},\"{MEMBER}\":null,\"{MEMBER}\":{CHUNK}}}"),
            format!("{HEAD},\"{MEMBER}\":{CHUNK},\"log\":{{\"from\":0,\"text\":\"private\"}}}}"),
            format!(
                "{HEAD},\"{MEMBER}\":{}}}",
                CHUNK.replace("\"cut\":false", "\"cut\":false,\"extra\":false")
            ),
        ] {
            assert!(matches!(extract(&source), PrivateReport::Malformed));
        }
    }
}
