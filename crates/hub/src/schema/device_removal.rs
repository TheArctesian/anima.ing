//! `deleteDevice`: the end of a device in each domain that keeps something about it.

use async_graphql::{Context, ID, Object, Result};

use crate::{
    api_errors::{begin, commit, internal, invalid, pool, schema_dependency},
    fleet::{
        access::Authenticated,
        bots::{
            runner::{channel::Link, on_channel},
            sign_ins::{self as bot_sign_ins, Removal},
        },
        devices::graphql::{device_id, stage_removal},
        events::{ClientAddr, Operator, Trail},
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
        remove(ctx, id).await?;
        Ok(ID(id.to_string()))
    }
}

/// Removes the device with its credentials and grants, and ends its sessions.
pub(super) async fn remove(ctx: &Context<'_>, id: DeviceId) -> Result<()> {
    let trail = Trail::from_context(ctx)?;
    let by = Actor {
        operator: schema_dependency::<Operator>(ctx)?.clone(),
        client: *schema_dependency::<ClientAddr>(ctx)?,
        at: trail.now,
    };
    let db = pool(ctx)?.clone();
    let live = schema_dependency::<Live>(ctx)?.clone();
    // A schema with no runner (a test of devices alone) has no run to stop.
    let runner = ctx.data_opt::<Link>().cloned();
    let mut tx = begin(ctx).await?;
    let sessions = DeviceSessions::prepare(&mut tx, id)
        .await
        .map_err(internal)?;
    // A copy of a sign-in of the hub does not outlive the node that it came from (TH198).
    let copies = bot_sign_ins::remove_from_device(&mut tx, id)
        .await
        .map_err(internal)?;
    for copy in &copies {
        let entry = bot_sign_ins::removed_entry(copy, Removal::DeviceDeleted);
        trail
            .clone()
            .write(&mut tx, entry)
            .await
            .map_err(internal)?;
    }
    stage_removal(ctx, &mut tx, id, trail).await?;
    // Disconnect even if the client drops the request while the commit is in progress.
    tokio::spawn(async move {
        commit(tx).await?;
        if let Some(runner) = &runner {
            for copy in &copies {
                runner.forget_sign_in(on_channel(copy.program), copy.copy);
            }
        }
        sessions.close(&db, &live, &by).await;
        Ok(())
    })
    .await
    .map_err(internal)?
}
