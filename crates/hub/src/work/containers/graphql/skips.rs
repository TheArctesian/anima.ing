//! The skip of one update (K1 `updateSkips`, `skipUpdate`, `unskipUpdate`; HOST-056, task H319).
//! It changes only a record of the hub, so its tier is none (UI-033); each change writes one audit
//! entry and one event with the device (LOG-004).

use async_graphql::{Context, ID, InputObject, Object, Result};
use chrono::{DateTime, Utc};
use serde_json::json;

use super::to_graphql;
use crate::{
    api_errors::{FieldError, begin, commit, internal, invalid, pool},
    fleet::{
        access::Authenticated,
        devices::Device,
        events::{AuditAction, AuditTarget, Severity, Source, Trail, TrailEntry},
    },
    ids::DeviceId,
    work::{
        catalogue,
        containers::skips::{self, Refusal, Skip, SkipKind, Target},
    },
};

/// K1 `UpdateSkipTarget`.
#[derive(InputObject)]
#[graphql(name = "UpdateSkipTarget")]
pub(super) struct TargetInput {
    device_id: ID,
    kind: SkipKind,
    subject: String,
}

impl TargetInput {
    fn target(self) -> Result<Target> {
        let device = self
            .device_id
            .parse::<DeviceId>()
            .map_err(|_| bad("deviceId", "That device id is not valid."))?;
        Ok(Target {
            device,
            kind: self.kind,
            subject: self.subject,
        })
    }
}

#[Object(name = "UpdateSkip")]
impl Skip {
    async fn device_id(&self) -> ID {
        ID(self.device.to_string())
    }

    async fn kind(&self) -> SkipKind {
        self.kind
    }

    async fn subject(&self) -> &str {
        &self.subject
    }

    async fn skipped(&self) -> &str {
        &self.skipped
    }

    async fn skipped_at(&self) -> DateTime<Utc> {
        self.skipped_at
    }
}

fn bad(field: &'static str, message: &str) -> async_graphql::Error {
    invalid(&[FieldError::new(field, message)])
}

fn refused(refusal: Refusal) -> async_graphql::Error {
    match refusal {
        Refusal::Image => bad("subject", "The hub cannot read newer images of this image."),
        Refusal::Entry => bad("subject", "The catalogue has no such entry."),
        Refusal::Digest => bad("skipped", "Give a digest: sha256: and 64 hex digits."),
        Refusal::Version => bad("skipped", "The catalogue does not pin this version now."),
    }
}

/// The revision of the recipe that the catalogue pins now for an entry.
fn revision_of(entry: &str) -> Option<String> {
    catalogue::entry(entry).map(|listed| listed.revision.clone())
}

fn entry(device: &Device, action: AuditAction, message: &str, skip: &Skip) -> TrailEntry {
    TrailEntry {
        source: Source::Device,
        severity: Severity::Info,
        device: Some((device.id, device.name.clone())),
        message: message.to_owned(),
        action,
        target: AuditTarget::Device(device.id),
        change: json!({
            "kind": skip.kind.as_str(),
            "subject": skip.subject,
            "skipped": skip.skipped,
        }),
    }
}

#[derive(Default)]
pub struct Query;

#[Object(name = "UpdateSkipsQuery")]
impl Query {
    /// The updates that the operator skipped on a device, by kind and subject (HOST-056).
    #[graphql(guard = "Authenticated")]
    async fn update_skips(&self, ctx: &Context<'_>, device_id: ID) -> Result<Vec<Skip>> {
        let device = device_id
            .parse::<DeviceId>()
            .map_err(|_| bad("deviceId", "That device id is not valid."))?;
        skips::of_device(pool(ctx)?, device, revision_of)
            .await
            .map_err(to_graphql)
    }
}

#[derive(Default)]
pub struct Mutation;

#[Object(name = "UpdateSkipsMutation")]
impl Mutation {
    /// Skip one update on a device until a different digest or version is found (HOST-056).
    #[graphql(guard = "Authenticated")]
    async fn skip_update(
        &self,
        ctx: &Context<'_>,
        target: TargetInput,
        skipped: String,
    ) -> Result<Skip> {
        let target = target.target()?;
        let listed =
            catalogue::entry(&target.subject).filter(|_| target.kind == SkipKind::EntryVersion);
        let pinned = listed.map(|listed| (listed.entry.version.as_str(), listed.revision.as_str()));
        let device = skips::device_of(pool(ctx)?, target.device)
            .await
            .map_err(to_graphql)?;
        let trail = Trail::from_context(ctx)?;
        let skip = target.skip(skipped, pinned, trail.now).map_err(refused)?;
        let mut tx = begin(ctx).await?;
        skips::put(&mut tx, &skip).await.map_err(to_graphql)?;
        trail
            .write(
                &mut tx,
                entry(&device, AuditAction::Create, "Update skipped.", &skip),
            )
            .await
            .map_err(internal)?;
        commit(tx).await?;
        Ok(skip)
    }

    /// Remove the skip of one update, so that it is listed again. True when there was one.
    #[graphql(guard = "Authenticated")]
    async fn unskip_update(&self, ctx: &Context<'_>, target: TargetInput) -> Result<bool> {
        let target = target.target()?.normal().map_err(refused)?;
        let device = skips::device_of(pool(ctx)?, target.device)
            .await
            .map_err(to_graphql)?;
        let trail = Trail::from_context(ctx)?;
        let mut tx = begin(ctx).await?;
        let Some(removed) = skips::remove(&mut tx, &target).await.map_err(to_graphql)? else {
            return Ok(false);
        };
        let message = "Update no longer skipped.";
        trail
            .write(
                &mut tx,
                entry(&device, AuditAction::Delete, message, &removed),
            )
            .await
            .map_err(internal)?;
        commit(tx).await?;
        Ok(true)
    }
}
