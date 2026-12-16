//! One hardware and policy snapshot for the whole list. Never expose the
//! private endpoint, certificate or an unpaired worker through GraphQL.
use super::{Context, DeviceId, HashMap, Result, internal, pool, schema_dependency, types::float};
use crate::{
    clock::Clock,
    fleet::{
        compute::{
            placement::{Machine, OverheadTable, speed},
            policy,
        },
        metrics,
    },
};
use chrono::{DateTime, Utc};
use daemon_core::hardware::Hardware;
use std::sync::Arc;

#[derive(Clone, Debug, async_graphql::SimpleObject)]
pub(super) struct ModelPool {
    pub worker: String,
    pub local_layers: u32,
    pub peer_layers: u32,
    pub remote_bytes: f64,
    pub measured_tps: Option<f64>,
}

pub(super) struct Snapshot<'a> {
    now: DateTime<Utc>,
    feed: Option<&'a metrics::Feed>,
    names: &'a HashMap<DeviceId, String>,
    hardware: HashMap<DeviceId, (Hardware, DateTime<Utc>)>,
    shares: HashMap<DeviceId, u8>,
    overheads: OverheadTable,
    history: speed::History,
}

impl<'a> Snapshot<'a> {
    pub(super) async fn read(
        ctx: &'a Context<'_>,
        names: &'a HashMap<DeviceId, String>,
    ) -> Result<Self> {
        let db = pool(ctx)?;
        let now = schema_dependency::<Arc<dyn Clock>>(ctx)?.now();
        let hardware = metrics::hardware(db).await.map_err(internal)?;
        let ids = hardware.keys().copied().collect::<Vec<_>>();
        let shares = policy::statuses(db, &ids, now)
            .await
            .map_err(internal)?
            .into_iter()
            .map(|s| (s.device, s.policy.memory_share))
            .collect();
        Ok(Self {
            now,
            names,
            feed: ctx.data_opt::<metrics::Feed>(),
            hardware,
            shares,
            overheads: OverheadTable::default(),
            history: speed::History::read(db, &ids, now)
                .await
                .map_err(internal)?,
        })
    }

    pub(super) fn speed(
        &self,
        device: DeviceId,
        size: u64,
        (name, variant): (&str, Option<(&str, &str)>),
    ) -> Option<speed::ModelSpeed> {
        let (hardware, _) = self.hardware.get(&device)?;
        let machine = Machine {
            hardware,
            memory_share: *self.shares.get(&device)?,
            overheads: &self.overheads,
        };
        speed::project(
            (size, name, variant),
            self.history.on(device),
            machine,
            None,
        )
    }

    pub(super) fn placement(&self, c: &super::Copy) -> Option<ModelPool> {
        let p = self
            .feed?
            .pools
            .placement(c.device, c.id.into(), self.now)?;
        Some(ModelPool {
            worker: self.names.get(&DeviceId::from(p.peer))?.clone(),
            peer_layers: p.peer_layers,
            local_layers: p.local_layers,
            remote_bytes: float(p.remote_bytes),
            measured_tps: p.measured_tps.filter(|t| t.is_finite() && *t > 0.0),
        })
    }
}
