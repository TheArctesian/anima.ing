//! `setUpScreenSharing`, `Device.screenSharingSetup` and `VncSettings.credentialSource` (K1;
//! LVS-001, LVS-005, LVS-006, R-NEW-lvs). The password never passes through GraphQL.

#![expect(
    clippy::unused_async_trait_impl,
    reason = "the async-graphql Enum derive generates async trait impls"
)]

use std::{collections::HashMap, sync::Arc};

use async_graphql::{
    Context, Enum, ID, Object, Result,
    dataloader::{DataLoader, Loader},
};
use sqlx::PgPool;
use uuid::Uuid;

use super::{credential::device_arg, error::to_graphql, trail};
use crate::{
    api_errors::{begin, commit, internal, invalid},
    fleet::{
        access::Authenticated,
        credentials::{self, EnteredBy, PasswordKind, password_sources},
        devices::{
            Error, FieldError, OperatingSystem, ScreenSharingSetup, store,
            store::screen_sharing::{self as setups, SetupRow},
        },
        events::Trail,
    },
    ids::DeviceId,
};

const NOT_LINUX: &str = "Screen sharing can be set up this way only on a Linux computer.";
const NO_DAEMON: &str =
    "This computer has no enrolled Anima daemon. Install the daemon on it, then try again.";

/// K1 `VncCredentialSource`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Enum)]
pub enum VncCredentialSource {
    /// An operator typed it.
    Operator,
    /// The daemon of the device set it (LVS-005).
    Daemon,
}

impl From<EnteredBy> for VncCredentialSource {
    fn from(by: EnteredBy) -> Self {
        match by {
            EnteredBy::Operator => Self::Operator,
            EnteredBy::Daemon => Self::Daemon,
        }
    }
}

#[derive(Default)]
pub struct ScreenSharingMutation;

#[Object]
impl ScreenSharingMutation {
    /// Asks the device's daemon to set up krfb with a new VNC password (LVS-001, LVS-006).
    /// Linux devices with an enrolled daemon only; else VALIDATION. Sets vnc.enabled, port 5900,
    /// username null.
    #[graphql(guard = "Authenticated")]
    async fn set_up_screen_sharing(
        &self,
        ctx: &Context<'_>,
        device_id: ID,
    ) -> Result<ScreenSharingSetup> {
        let id = device_arg(&device_id).map_err(|error| invalid(&[error]))?;
        let trail = Trail::from_context(ctx)?;
        let now = trail.now;
        let mut tx = begin(ctx).await?;
        let device = store::fetch(&mut *tx, id).await.map_err(to_graphql)?;
        let refused = |message: &str| invalid(&[FieldError::new("deviceId", message)]);
        if device.os != OperatingSystem::Linux {
            return Err(refused(NOT_LINUX));
        }
        let enrolled = setups::daemon_enrolled(&mut tx, id, now)
            .await
            .map_err(to_graphql)?;
        if !enrolled {
            return Err(refused(NO_DAEMON));
        }
        let request = Uuid::new_v4();
        let setup = setups::request(&mut tx, id, (request, now))
            .await
            .map_err(to_graphql)?;
        setups::turn_on_vnc(&mut tx, id).await.map_err(to_graphql)?;
        trail
            .write(&mut tx, trail::screen_sharing_requested(&device, request))
            .await
            .map_err(internal)?;
        commit(tx).await?;
        Ok(setup)
    }
}

/// `Device.screenSharingSetup` of each device that was ever asked: one query per batch.
pub struct ScreenSharingSetupOf(PgPool);

impl Loader<DeviceId> for ScreenSharingSetupOf {
    type Value = ScreenSharingSetup;
    type Error = Arc<Error>;

    async fn load(
        &self,
        keys: &[DeviceId],
    ) -> Result<HashMap<DeviceId, ScreenSharingSetup>, Self::Error> {
        let rows = setups::setups(&self.0, keys).await.map_err(Arc::new)?;
        rows.into_iter()
            .map(|row: SetupRow| Ok((row.device_id, row.into_setup()?)))
            .collect::<Result<_, Error>>()
            .map_err(Arc::new)
    }
}

/// `VncSettings.credentialSource` of each device with a VNC password: one query per batch.
pub struct VncCredentialSourceOf(PgPool);

impl Loader<DeviceId> for VncCredentialSourceOf {
    type Value = VncCredentialSource;
    type Error = Arc<credentials::Error>;

    async fn load(
        &self,
        keys: &[DeviceId],
    ) -> Result<HashMap<DeviceId, VncCredentialSource>, Self::Error> {
        let sources = password_sources(&self.0, keys, PasswordKind::Vnc)
            .await
            .map_err(Arc::new)?;
        Ok(sources
            .into_iter()
            .map(|(device, by)| (device, by.into()))
            .collect())
    }
}

/// The loader behind `Device.screenSharingSetup`; no cache.
#[must_use]
pub fn screen_sharing_setup_loader(pool: PgPool) -> DataLoader<ScreenSharingSetupOf> {
    DataLoader::new(ScreenSharingSetupOf(pool), tokio::spawn)
}

/// The loader behind `VncSettings.credentialSource`; no cache.
#[must_use]
pub fn vnc_credential_source_loader(pool: PgPool) -> DataLoader<VncCredentialSourceOf> {
    DataLoader::new(VncCredentialSourceOf(pool), tokio::spawn)
}
