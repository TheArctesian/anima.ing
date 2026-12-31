//! `deleteDevice`: the end of a device in each domain that keeps something about it.

use std::sync::Arc;

use async_graphql::{Context, ID, Object, Result};
use sqlx::PgPool;

use crate::{
    api_errors::{commit, internal, invalid, pool, schema_dependency},
    clock::Clock,
    fleet::{
        access::Authenticated,
        bots::{
            runner::channel::Link,
            sign_ins::{self as bot_sign_ins, Removal},
        },
        devices::graphql::{device_id, stage_removal},
        events::{Bus, ClientAddr, Operator, Trail},
        sessions::{Actor, DeviceSessions, Live},
    },
    ids::DeviceId,
};

#[derive(Default)]
pub struct DeviceRemoval;

#[Object(name = "DeviceRemovalMutation")]
impl DeviceRemoval {
    #[graphql(guard = "Authenticated")]
    async fn delete_device(&self, ctx: &Context<'_>, id: ID) -> Result<ID> {
        let id = device_id(&id).map_err(|error| invalid(&[error]))?;
        Removing::from_context(ctx)?.remove(id).await?;
        Ok(ID(id.to_string()))
    }
}

/// Who removes a device, and what the removal has to reach.
#[derive(Clone)]
pub(super) struct Removing {
    pub db: PgPool,
    pub bus: Bus,
    pub live: Live,
    /// A schema with no runner (a test of devices alone) has no run to stop.
    pub runner: Option<Link>,
    pub by: Actor,
}

impl Removing {
    pub(super) fn from_context(ctx: &Context<'_>) -> Result<Self> {
        Ok(Self {
            db: pool(ctx)?.clone(),
            bus: schema_dependency::<Bus>(ctx)?.clone(),
            live: schema_dependency::<Live>(ctx)?.clone(),
            runner: ctx.data_opt::<Link>().cloned(),
            by: Actor {
                operator: schema_dependency::<Operator>(ctx)?.clone(),
                client: *schema_dependency::<ClientAddr>(ctx)?,
                at: schema_dependency::<Arc<dyn Clock>>(ctx)?.now(),
            },
        })
    }

    /// Removes the device with its credentials and grants, and ends its sessions.
    pub(super) async fn remove(self, id: DeviceId) -> Result<()> {
        let who = (self.by.operator.clone(), self.by.client);
        let trail = Trail::new(&self.bus, who, self.by.at);
        let mut tx = self.db.begin().await.map_err(internal)?;
        let sessions = DeviceSessions::prepare(&mut tx, id)
            .await
            .map_err(internal)?;
        // A copy of a sign-in of the hub does not outlive the node that it came from (TH198).
        let copies = bot_sign_ins::remove_from_device(&mut tx, (id, None), trail.now)
            .await
            .map_err(internal)?;
        stage_removal(&mut tx, id, trail.clone()).await?;
        // After each row lock: an entry holds the lock of the audit chain until the commit.
        for copy in &copies {
            let entry = bot_sign_ins::removed_entry(copy, Removal::DeviceDeleted);
            trail
                .clone()
                .write(&mut tx, entry)
                .await
                .map_err(internal)?;
        }
        let Self {
            db,
            live,
            runner,
            by,
            ..
        } = self;
        // Disconnect even if the client drops the request while the commit is in progress.
        tokio::spawn(async move {
            commit(tx).await?;
            if let Some(runner) = &runner {
                for copy in &copies {
                    runner.forget_sign_in(copy.account, copy.copy);
                }
            }
            sessions.close(&db, &live, &by).await;
            Ok(())
        })
        .await
        .map_err(internal)?
    }
}
