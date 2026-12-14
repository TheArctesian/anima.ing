//! The key of a device for a person (K10 Section 15.10, R-750; CMD-030): the fields of a
//! device, and the mutations that confirm the `waiting` key, ask for a rotation and remove the
//! key. Each mutation is a trust decision: closed to an API key, with no MCP tool (MCP-005),
//! and each writes one audit entry and one event in its transaction (LOG-005).
#![expect(
    clippy::unused_async_trait_impl,
    reason = "the async-graphql Enum derive generates async trait impls"
)]

use async_graphql::{Context, Enum, ID, MergedObject, Object, Result, SimpleObject};
use chrono::{DateTime, Utc};
use serde_json::json;

use crate::fleet::metrics::ingest::device_key::store::{self, KeyRow};
use crate::{
    api_errors::{ErrorCode, FieldError, begin, coded, commit, internal, invalid, pool},
    fleet::{
        access::{Authenticated, operator_only},
        devices::{self, Device},
        events::{AuditAction, AuditTarget, Severity, Source, Trail, TrailEntry},
    },
    ids::DeviceId,
};

/// Where the machine says it keeps the key; the hub cannot prove it (K10 Section 15.3).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Enum)]
pub enum DeviceKeyKind {
    Hardware,
    File,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Enum)]
pub enum DeviceKeyState {
    /// Signs the requests of the device.
    Confirmed,
    /// Waits for a person to compare its identifier and confirm it.
    Waiting,
}

/// A key of a device. Not secret: the public part stays at the hub.
#[derive(Clone, Debug, PartialEq, Eq, SimpleObject)]
pub struct DeviceKey {
    /// The base64url of the SHA-256 of the public part, as `anima-daemon device-key show`
    /// prints it at the machine.
    pub key_id: String,
    /// What the machine says, which the hub cannot prove.
    pub kind: DeviceKeyKind,
    pub state: DeviceKeyState,
    /// The first key of a device enrolled before task W7, taken with no person in the first
    /// 7 days.
    pub accepted_on_first_use: bool,
    pub added_at: DateTime<Utc>,
    /// The address that sent the key.
    pub address: Option<String>,
    pub confirmed_at: Option<DateTime<Utc>>,
    /// The last request that the key signed, to the minute.
    pub last_signed_at: Option<DateTime<Utc>>,
}

impl DeviceKey {
    fn of(row: KeyRow) -> Self {
        Self {
            key_id: row.key_id,
            kind: if row.kind == "hardware" {
                DeviceKeyKind::Hardware
            } else {
                DeviceKeyKind::File
            },
            state: if row.state == "confirmed" {
                DeviceKeyState::Confirmed
            } else {
                DeviceKeyState::Waiting
            },
            accepted_on_first_use: row.first_use,
            added_at: row.added_at,
            address: row.address.map(|address| address.to_string()),
            confirmed_at: row.confirmed_at,
            last_signed_at: row.last_signed_at,
        }
    }
}

/// The `confirmed` and the `waiting` key of the device, the `confirmed` key first.
///
/// # Errors
/// The database cannot answer.
pub async fn device_keys(
    db: &sqlx::PgPool,
    device: DeviceId,
) -> Result<Vec<DeviceKey>, sqlx::Error> {
    Ok(store::keys_of(db, device)
        .await?
        .into_iter()
        .map(DeviceKey::of)
        .collect())
}

#[derive(Default)]
pub struct Mutation;

/// The mutations of the daemon token and of its device key, as one member of the schema's
/// `Mutation`: each member of a merged object resolves one level deeper than the member after
/// it, and a debug build runs each test on a stack of 2 MiB.
#[derive(MergedObject, Default)]
pub struct DaemonCredentialMutation(super::Mutation, Mutation);

#[Object(name = "DeviceKeyMutation")]
impl Mutation {
    /// Confirms the `waiting` key of the device after the person compared `keyId` with the
    /// one that `anima-daemon device-key show` prints at the machine; the key that was
    /// `confirmed` before is `retired`. `CONFLICT` when the `waiting` key is a different one.
    /// Login or browser token only.
    #[graphql(guard = "Authenticated")]
    async fn confirm_device_key(
        &self,
        ctx: &Context<'_>,
        device_id: ID,
        key_id: String,
    ) -> Result<Device> {
        operator_only(ctx, "confirmDeviceKey")?;
        let device = device_of(ctx, &device_id).await?;
        let trail = Trail::from_context(ctx)?;
        let mut tx = begin(ctx).await?;
        if !store::confirm(&mut tx, device.id, &key_id, trail.now)
            .await
            .map_err(internal)?
        {
            return Err(coded(
                "The key that waits for this device is not that key. Compare the identifier again.",
                ErrorCode::Conflict,
            ));
        }
        let message = format!("Confirmed the device key {key_id} of {}.", device.name);
        let entry = entry(&device, (AuditAction::Accept, message), &key_id);
        trail.write(&mut tx, entry).await.map_err(internal)?;
        commit(tx).await?;
        Ok(device)
    }

    /// Asks the daemon of the device to renew its token with a new key at once (K10 Section
    /// 15.7). `NOT_FOUND` when the device has no `confirmed` key. Login or browser token only.
    #[graphql(guard = "Authenticated")]
    async fn rotate_device_key(&self, ctx: &Context<'_>, device_id: ID) -> Result<Device> {
        operator_only(ctx, "rotateDeviceKey")?;
        let device = device_of(ctx, &device_id).await?;
        let trail = Trail::from_context(ctx)?;
        let mut tx = begin(ctx).await?;
        if !store::ask_rotation(&mut tx, device.id, trail.now)
            .await
            .map_err(internal)?
        {
            return Err(coded(
                "This device has no confirmed device key.",
                ErrorCode::NotFound,
            ));
        }
        let message = format!("Asked {} for a new device key.", device.name);
        let entry = entry(&device, (AuditAction::Update, message), "rotation");
        trail.write(&mut tx, entry).await.map_err(internal)?;
        commit(tx).await?;
        Ok(device)
    }

    /// Removes each key of the device: it then gets nothing that needs a key until a new key is
    /// confirmed or it enrols again (K10 Section 15.8). Login or browser token only.
    #[graphql(guard = "Authenticated")]
    async fn remove_device_key(&self, ctx: &Context<'_>, device_id: ID) -> Result<Device> {
        operator_only(ctx, "removeDeviceKey")?;
        let device = device_of(ctx, &device_id).await?;
        let trail = Trail::from_context(ctx)?;
        let mut tx = begin(ctx).await?;
        let removed = store::retire_all(&mut tx, device.id, trail.now)
            .await
            .map_err(internal)?;
        if removed > 0 {
            let message = format!("Removed the device key of {}.", device.name);
            let entry = entry(&device, (AuditAction::Delete, message), "all");
            trail.write(&mut tx, entry).await.map_err(internal)?;
        }
        commit(tx).await?;
        Ok(device)
    }
}

async fn device_of(ctx: &Context<'_>, id: &ID) -> Result<Device> {
    let id: DeviceId = id
        .parse()
        .map_err(|_| invalid(&[FieldError::new("deviceId", "That id is not valid.")]))?;
    devices::get(pool(ctx)?, id)
        .await
        .map_err(|error| match error {
            devices::Error::NotFound(_) => coded("No such device.", ErrorCode::NotFound),
            other => internal(other),
        })
}

/// The audit entry and event of a change of the key of `device`; `key` is the key identifier,
/// which is public.
fn entry(device: &Device, (action, message): (AuditAction, String), key: &str) -> TrailEntry {
    TrailEntry {
        source: Source::Metrics,
        severity: Severity::Info,
        device: Some((device.id, device.name.clone())),
        message,
        action,
        target: AuditTarget::Device(device.id),
        change: json!({ "deviceKeyId": key }),
    }
}
