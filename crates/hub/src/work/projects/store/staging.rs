//! A2t and A2n. Staging storage exists only in disposable test databases.

mod registration;
pub(crate) use registration::register_service;

use crate::ids::{DeviceId, OperatorId, ProjectId};
use sqlx::PgConnection;
use uuid::Uuid;

#[derive(Debug, PartialEq, Eq, sqlx::FromRow)]
pub(crate) struct Observed {
    pub project: ProjectId,
    pub service: Uuid,
    pub application: Uuid,
    pub device: DeviceId,
    pub installation: Uuid,
    pub enrollment: Uuid,
    pub browser: Option<crate::ids::TokenId>,
}

/// Select by immutable approval and check the operator's independent current service scope.
/// A missing, superseded or uncertain review cannot resolve a different service.
pub(crate) async fn lookup(
    conn: &mut PgConnection,
    owner: OperatorId,
    (binding, revision, review): (Uuid, i32, Uuid),
) -> Result<Option<Observed>, sqlx::Error> {
    sqlx::query_as(
        "SELECT r.project, r.service, r.application, r.device, r.installation, r.enrollment, s.browser
         FROM projects.staging_reviews r
         JOIN projects.staging_scope s USING (project, service, owner, application, device,
                                              registration, association, epoch, entitlement)
         JOIN projects.projects p ON p.id=r.project
         WHERE r.owner=$1 AND r.binding=$2 AND r.revision=$3 AND r.review=$4
           AND NOT EXISTS (SELECT FROM projects.staging_reviews newer
             WHERE (newer.binding=r.binding OR (newer.project,newer.service)=(r.project,r.service))
               AND newer.revision>r.revision)
           AND r.environment='staging' AND r.review=s.current_review
           AND s.confirmed AND s.eligible AND s.settled",
    )
    .bind(owner)
    .bind(binding)
    .bind(revision)
    .bind(review)
    .fetch_optional(conn)
    .await
}
