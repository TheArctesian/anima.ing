//! At most one candidate is loaded. Never publish a benchmark as a ready copy.
use super::super::{Ask, At, Loads, Memory, OnNode, offload::Attempt, steps::By};
use super::{
    Peer,
    client::{Probe, Session},
    history::{Cost, Engine, History, Snapshot, wins},
    planner::{Layout, Plan},
};
use daemon_core::model_work::{cause::Cause, memory::OnServer};
use std::{
    collections::BTreeSet,
    time::{Duration, Instant},
};

use uuid::Uuid;

#[derive(Default)]
pub(in crate::model::load) struct Placements {
    pub(in crate::model::load) releases: BTreeSet<Uuid>,
    pub(in crate::model::load) peer: Option<Peer>,
    current: Option<Placement>,
    history: History,
    pressure: Option<(Uuid, Instant)>,
    sample: Option<(Snapshot, Option<Cost>)>,
    retry: Retry,
    offline: Retry,
    failed_split: Retry,
    peer_limit: Option<recovery::PeerLimit>,
    pub(in crate::model::load) trial: Option<Uuid>,
}

struct Placement {
    measured_tps: Option<f64>,
    copy: Uuid,
    plan: Plan,
    session: Option<Session>,
}
mod compare;
mod recovery;
mod samples;
mod selection;
use selection::Choice;

// A dead peer must not delay every load. Keep this independent of the
// cooldown on model comparisons so local alternatives can still compete.
#[derive(Default)]
struct Retry(Option<(Uuid, Instant)>);

impl Retry {
    fn defer(&mut self, id: Uuid, now: Instant) {
        self.0 = Some((id, now + Duration::from_mins(10)));
    }
    fn waiting(&self, id: Uuid, now: Instant) -> bool {
        self.0
            .is_some_and(|(which, until)| which == id && until > now)
    }
}

impl Placements {
    pub(in crate::model::load) fn preset(&self, text: String) -> String {
        let Some(p) = &self.current else {
            return text;
        };
        let header = format!("\n[{}]\n", p.copy);
        let mut flags = p.plan.flags(p.session.as_ref().map(|s| s.port));
        if !text.split_once(&header).is_some_and(|(_, section)| {
            section
                .split("\n[")
                .next()
                .is_some_and(|body| body.contains("\nctx-size = "))
        }) {
            flags.push_str("ctx-size = 4096\n");
        }
        text.replacen(&header, &format!("{header}{flags}"), 1)
    }
    pub(in crate::model::load) fn forget(&mut self, copy: Uuid) {
        if self.current.as_ref().is_some_and(|p| p.copy == copy) {
            self.current = None;
            self.pressure = None;
        }
    }
    pub(in crate::model::load) fn tracks(&self, copy: Uuid) -> bool {
        self.current.as_ref().is_some_and(|p| p.copy == copy)
    }
}

impl Loads {
    async fn dimensions(&self, node: &OnNode, share: u8) -> Option<(Layout, u64, u64)> {
        let path = node.model.clone();
        let layout = tokio::task::spawn_blocking(move || Layout::read(&path))
            .await
            .ok()??;
        let usable = self.budget(share.min(self.policy_share)).await;
        Some((
            layout,
            *usable.get(&Memory::Main)?,
            *usable.get(&Memory::Gpu(0))?,
        ))
    }

    pub(in crate::model::load) async fn try_automatic(
        &mut self,
        at: &At<'_>,
        ask: &Ask<'_>,
        node: &OnNode,
    ) -> Result<bool, Cause> {
        // Never benchmark when the existing reservation fits. Let room()
        // enforce the usual multi-copy placement, pins and explicit settings.
        if node
            .held
            .parts
            .iter()
            .all(|(m, b)| at.usable.get(m).is_some_and(|n| n >= b))
        {
            return Ok(false);
        }
        if !self.eligible(at, ask, node) {
            return self.try_offload(at, ask, node).await.map(Attempt::ready);
        }
        let Some(mut choice) = self.candidate(at, (ask, node), true).await else {
            return self.try_offload(at, ask, node).await.map(Attempt::ready);
        };
        tracing::info!(copy=%ask.copy,local=?choice.local,split=?choice.remote.as_ref().map(|(_,p)| p),magnitude=choice.magnitude,"Compared eligible model placements");
        self.pool.trial = Some(ask.copy);
        let result = self.compare(at, ask, (node, &mut choice)).await;
        self.pool.trial = None;
        self.pool.sample = None;
        if result == Ok(true) {
            self.publish_load(at, ask.copy);
        }
        result
    }

    async fn apply(
        &mut self,
        at: &At<'_>,
        (node, grant): (&OnNode, Option<recovery::Return<'_>>),
        (plan, session): (Plan, Option<Session>),
    ) -> Result<(), Cause> {
        let share = if session.is_some() {
            let lease = self
                .pool
                .peer
                .as_ref()
                .and_then(super::Peer::lease)
                .ok_or(Cause::MemoryBusy)?;
            lease.share.min(self.policy_share)
        } else {
            self.policy_share
        };
        let budget = self.budget(share).await;
        if plan.ram > *budget.get(&Memory::Main).unwrap_or(&0)
            || plan.gpu > *budget.get(&Memory::Gpu(0)).unwrap_or(&0)
            || session.as_ref().is_some_and(|s| s.lost() || s.draining())
            || !self.copies.is_empty()
            || self.lending.load(std::sync::atomic::Ordering::Acquire)
        {
            return Err(Cause::MemoryBusy);
        }
        let by = match grant {
            Some(grant) if grant.allowed(Instant::now()) => By::Return(grant.waiting),
            Some(_) => return Err(Cause::MemoryBusy),
            None => By::Order,
        };
        let mut copy = node.clone();
        let id = copy.held.copy;
        copy.held.parts = vec![(Memory::Main, plan.ram), (Memory::Gpu(0), plan.gpu)];
        copy.held.reserved = plan.ram + plan.gpu;
        copy.held.state = OnServer::Loading;
        self.pool.current = Some(Placement {
            measured_tps: None,
            copy: id,
            plan,
            session,
        });
        tracing::info!(copy=%id,?plan,"Loading llama.cpp placement");
        self.load_one(at, copy, &by).await
    }

    fn failed_peer(&self) -> bool {
        self.pool
            .current
            .as_ref()
            .and_then(|p| p.session.as_ref())
            .is_some_and(|s| s.lost() || s.draining())
    }

    async fn remove_trial(&mut self, at: &At<'_>, copy: Uuid) -> Result<(), Cause> {
        if self.unload_one(at, copy, false).await {
            Ok(())
        } else {
            Err(Cause::MemoryBusy)
        }
    }
}

#[cfg(test)]
mod lifecycle;
mod report;
