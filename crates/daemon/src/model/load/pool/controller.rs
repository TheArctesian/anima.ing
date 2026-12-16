//! At most one candidate is loaded. Never publish a benchmark as a ready copy.
use super::super::{Ask, At, Loads, Memory, OnNode, steps::By};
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
use tokio::time::timeout;
use uuid::Uuid;

#[derive(Default)]
pub(in crate::model::load) struct Placements {
    pub(in crate::model::load) releases: BTreeSet<Uuid>,
    pub(in crate::model::load) peer: Option<Peer>,
    current: Option<Placement>,
    history: History,
    sample: Option<Snapshot>,
    retry: Option<(Uuid, Instant)>,
    pub(in crate::model::load) trial: Option<Uuid>,
}

struct Placement {
    measured_tps: Option<f64>,
    copy: Uuid,
    plan: Plan,
    session: Option<Session>,
}
mod samples;
mod selection;
use selection::Choice;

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
            return self.try_offload(at, ask, node).await;
        }
        let Some(mut choice) = self.candidate(at, ask, node).await else {
            return self.try_offload(at, ask, node).await;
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
        node: &OnNode,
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
        self.load_one(at, copy, &By::Order).await
    }

    async fn compare(
        &mut self,
        at: &At<'_>,
        ask: &Ask<'_>,
        run: (&OnNode, &mut Choice),
    ) -> Result<bool, Cause> {
        let (node, choice) = run;
        let measure = choice.remote.is_some() || (choice.magnitude && choice.paged.is_some());
        if choice.remote.is_some() {
            if self.compare_split(at, node, choice).await? {
                return Ok(true);
            }
        } else if self.compare_paging(at, node, choice).await? {
            return Ok(true);
        }
        if self.copies.contains_key(&ask.copy) {
            return Err(Cause::MemoryBusy);
        }
        let Some(local) = choice.local else {
            return Ok(false);
        };
        if measure && local.measured.is_none() {
            self.pool.sample = Some(choice.key);
        }
        if local.engine == Engine::Magnitude && self.try_offload(at, ask, node).await? {
            return Ok(true);
        }
        if let Some(plan) = choice.paged {
            let time = measure && (local.measured.is_none() || local.engine != Engine::Paged);
            let loaded = self.start_paged(at, node, (choice.key, plan, time)).await;
            if loaded.is_ok() {
                return Ok(true);
            }
            if !choice.magnitude || local.engine == Engine::Magnitude || !self.copies.is_empty() {
                return loaded.map(|_| true);
            }
            return self.try_offload(at, ask, node).await;
        }
        Ok(false)
    }

    async fn compare_split(
        &mut self,
        at: &At<'_>,
        node: &OnNode,
        choice: &mut Choice,
    ) -> Result<bool, Cause> {
        let Some((link, plan)) = choice.remote.take() else {
            return Ok(false);
        };
        // Never unload a newly selected local model to benchmark a peer.
        // A later cold load may compare a single trial with its cached baseline.
        if choice.local.is_some_and(|base| {
            base.measured.is_none()
                || link.rtt > Duration::from_millis(50)
                || link.transfer > Duration::from_millis(250)
        }) {
            return Ok(false);
        }
        let started = Instant::now();
        if let Ok(Some(session)) = timeout(Duration::from_secs(23), link.reserve(plan.remote)).await
        {
            let loaded = self.apply(at, node, (plan, Some(session))).await;
            if loaded.is_ok()
                && let Some(cost) = self.measure(at, choice.key.copy, started.elapsed()).await
                && wins(choice.local, cost)
                && !self.failed_peer()
            {
                tracing::info!(copy=%choice.key.copy,?cost,?plan,"Selected measured model split");
                return Ok(true);
            }
            self.remove_trial(at, node.held.copy).await?;
        }
        self.pool.retry = Some((node.held.copy, Instant::now() + Duration::from_mins(10)));
        Ok(false)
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

    // Check before lost() removes the copy and its placement. Never replay prompts.
    pub(in crate::model::load) async fn recover(&mut self, at: &At<'_>, permitted: bool) {
        let Some(p) = self.pool.current.as_ref() else {
            return;
        };
        let Some(session) = p.session.as_ref() else {
            return;
        };
        let Some(node) = self.copies.get(&p.copy).cloned() else {
            return;
        };
        let Some(router) = at.routers.get(&node.server) else {
            return;
        };
        let dead = session.lost();
        if !dead
            && (!session.draining()
                || router
                    .usage(p.copy)
                    .await
                    .is_none_or(|u| u.in_progress != 0))
        {
            return;
        }
        self.pool.retry = Some((node.held.copy, Instant::now() + Duration::from_mins(10)));
        if !self.unload_one(at, node.held.copy, false).await
            || !permitted
            || !self.copies.is_empty()
        {
            return;
        }
        let Some((layout, ram, gpu)) = self.dimensions(&node, self.policy_share).await else {
            return;
        };
        if let Some(local) = layout.plan(ram, gpu, 0) {
            tracing::warn!(copy=%node.held.copy,dead,"Model peer unavailable, returning to local serving");
            let _ = self.apply(at, &node, (local, None)).await;
        }
    }
}

#[cfg(test)]
mod lifecycle;
mod report;
