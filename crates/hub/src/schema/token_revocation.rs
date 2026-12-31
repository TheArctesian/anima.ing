//! `revokeDaemonToken` (MET-013): wiring, because the end of the trust in a node crosses two
//! domains. The daemon token goes in `metrics`; each copy of a sign-in that the hub took from that
//! node goes in `bots`, in the same transaction, as the hub can no longer see a sign-out there
//! (K8 Section 14.2, K12 Section 8.3; TH218). After the commit the runner forgets those copies and
//! their runs stop.

use async_graphql::{Context, ID, Object, Result};

use crate::{
    api_errors::{begin, commit, internal},
    fleet::{
        access::Authenticated,
        bots::{
            runner::channel::Link,
            sign_ins::{self as bot_sign_ins, Removal},
        },
        devices::Device,
        events::Trail,
        metrics::graphql::revoke_daemon_token,
    },
};

#[derive(Default)]
pub struct TokenRevocation;

#[Object(name = "TokenRevocationMutation")]
impl TokenRevocation {
    /// Ends the device's daemon token and its unused codes; the next push or renewal with the
    /// token is refused. The metrics source stays `DAEMON` (MET-013, R-092 D-7).
    #[graphql(guard = "Authenticated")]
    async fn revoke_daemon_token(&self, ctx: &Context<'_>, device_id: ID) -> Result<Device> {
        let trail = Trail::from_context(ctx)?;
        // A schema with no runner (a test of metrics alone) has no run to stop.
        let runner = ctx.data_opt::<Link>();
        let mut tx = begin(ctx).await?;
        let (device, revoked) = revoke_daemon_token(ctx, &mut tx, &device_id).await?;
        let copies = bot_sign_ins::remove_from_device(&mut tx, (device.id, None), trail.now)
            .await
            .map_err(internal)?;
        trail
            .clone()
            .write(&mut tx, revoked)
            .await
            .map_err(internal)?;
        for copy in &copies {
            let entry = bot_sign_ins::removed_entry(copy, Removal::DeviceRevoked);
            trail
                .clone()
                .write(&mut tx, entry)
                .await
                .map_err(internal)?;
        }
        commit(tx).await?;
        if let Some(runner) = runner {
            for copy in &copies {
                runner.forget_sign_in(copy.account, copy.copy);
            }
        }
        Ok(device)
    }
}
