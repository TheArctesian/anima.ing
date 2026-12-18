//! Pin the review once, then pin the operation when the operator approves it.
use std::sync::OnceLock;

use crate::failure::Failure;

use super::super::{
    Status,
    hosting_status::{HostingAction, HostingRequestState, HostingReviewBlocker},
};

fn changed() -> Failure {
    Failure::Conflict {
        message: "Cannot confirm the same Hosting request, review and install. Read the original request again.".to_owned(),
    }
}

pub(in crate::hosting) fn checked(id: &str, row: Status) -> Result<Status, Failure> {
    let exact = uuid::Uuid::parse_str(id).is_ok_and(|uuid| !uuid.is_nil())
        && row.id == id
        && matches!(row.action, HostingAction::CATALOGUE_INSTALL)
        && row.review_path == format!("/hosting/requests/{id}")
        && row.revision > 0
        && !row.entry_id.trim().is_empty()
        && !row.recipe_revision.trim().is_empty()
        && !row.device_id.trim().is_empty();
    if !exact || !consistent(&row) {
        return Err(changed());
    }
    Ok(row)
}

fn consistent(row: &Status) -> bool {
    match (&row.state, &row.job_id, &row.application_id) {
        (HostingRequestState::QUEUED, Some(job), Some(app)) => {
            row.blocker.is_none() && !job.trim().is_empty() && !app.trim().is_empty()
        }
        (HostingRequestState::PENDING_REVIEW, None, None) => {
            row.job_state.is_none()
                && matches!(
                    row.blocker,
                    Some(
                        HostingReviewBlocker::OPERATOR_APPROVAL_REQUIRED
                            | HostingReviewBlocker::HOSTED_APPROVAL_UNAVAILABLE
                    )
                )
        }
        (HostingRequestState::EXPIRED, None, None) => {
            row.job_state.is_none() && row.blocker.is_none()
        }
        _ => false,
    }
}

#[derive(Default)]
pub(super) struct Binding {
    review: OnceLock<Status>,
    operation: OnceLock<(String, String)>,
}

impl Binding {
    pub(super) fn check(&self, row: Status) -> Result<Status, Failure> {
        let first = self.review.get_or_init(|| row.clone());
        if row.revision != first.revision
            || row.expires_at != first.expires_at
            || row.device_id != first.device_id
            || row.entry_id != first.entry_id
            || row.recipe_revision != first.recipe_revision
            || row.entry_version != first.entry_version
            || row.needs_open_to_network != first.needs_open_to_network
            || row.device_name != first.device_name
            || row.entry_name != first.entry_name
        {
            return Err(changed());
        }
        if let (Some(job), Some(app)) = (&row.job_id, &row.application_id) {
            let (old_job, old_app) = self.operation.get_or_init(|| (job.clone(), app.clone()));
            if old_job != job || old_app != app {
                return Err(changed());
            }
        } else if self.operation.get().is_some() {
            return Err(changed());
        }
        Ok(row)
    }
}
