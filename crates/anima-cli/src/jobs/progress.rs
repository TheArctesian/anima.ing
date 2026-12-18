//! Bounded job observations. Use a separate selection so no log is requested.
use super::documents::{JobProgress, job_progress};
use crate::{failure::Failure, hosting::watch_receipts, hub::Hub};
use serde::{Deserialize, Deserializer};
use std::time::Duration;
use uuid::Uuid;

pub(crate) fn checks<'de, D: Deserializer<'de>>(input: D) -> Result<Option<u16>, D::Error> {
    match u16::deserialize(input)? {
        n @ 1..=20 => Ok(Some(n)),
        _ => Err(serde::de::Error::custom("Choose 1 to 20 checks")),
    }
}

fn unavailable() -> Failure {
    Failure::Conflict {
        message:
            "Could not confirm current job status. Check access and resume with the same job ID."
                .into(),
    }
}

pub(crate) async fn read(
    hub: &Hub,
    id: String,
    limit: u16,
) -> Result<job_progress::ResponseData, Failure> {
    use job_progress::WorkJobState::{CLAIMED, FINISHING, PREPARING, QUEUED, RUNNING};
    let expected = Uuid::parse_str(&id)
        .ok()
        .filter(|v| !v.is_nil())
        .ok_or_else(unavailable)?;
    let poll = watch_receipts(
        || async {
            let response = hub
                .run::<JobProgress>(job_progress::Variables { id: id.clone() })
                .await?;
            let row = &response.job.as_ref().ok_or_else(unavailable)?.job;
            if row.id != expected.to_string()
                || row.attempt < 0
                || matches!(row.state, job_progress::WorkJobState::Other(_))
            {
                return Err(unavailable());
            }
            Ok(response)
        },
        |response| {
            !response.job.as_ref().is_some_and(|row| {
                matches!(
                    row.job.state,
                    QUEUED | CLAIMED | PREPARING | RUNNING | FINISHING
                )
            })
        },
        limit,
        None,
    );
    Ok(tokio::time::timeout(Duration::from_secs(25), poll)
        .await
        .map_err(|_| unavailable())??
        .request)
}
