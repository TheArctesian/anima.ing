//! At most one candidate is loaded. Never publish a benchmark as a ready copy.
use super::super::{Ask, At, Loads, Memory, OnNode, steps::By};
use super::{
    Peer,
    client::{Probe, Session},
    history::{Baseline, wins},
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
    baseline: Option<Baseline>,
    retry: Option<(Uuid, Instant)>,
    pub(in crate::model::load) trial: Option<Uuid>,
}

struct Placement {
    measured_tps: Option<f64>,
    copy: Uuid,
    plan: Plan,
    session: Option<Session>,
}
struct Choice {
    peer: Peer,
    local: Option<Plan>,
    split: Plan,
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
        }
    }
    pub(in crate::model::load) fn tracks(&self, copy: Uuid) -> bool {
        self.current.as_ref().is_some_and(|p| p.copy == copy)
    }
}

async fn probe(peer: Peer) -> Option<Probe> {
    timeout(Duration::from_secs(12), Probe::connect(peer))
        .await
        .ok()?
}

async fn choose(peer: Peer, layout: Layout, ram: u64, gpu: u64) -> Option<Choice> {
    let local = layout.plan(ram, gpu, 0);
    if local.is_some_and(|p| p.deficit == 0) {
        return None;
    }
    let link = probe(peer.clone()).await?;
    let split = layout.plan(ram, gpu, link.capacity)?;
    if split.peer_layers == 0
        || (local.is_some()
            && (link.rtt > Duration::from_millis(50) || link.transfer > Duration::from_millis(250)))
    {
        return None;
    }
    Some(Choice { peer, local, split })
}

impl Loads {
    fn eligible(&self, at: &At<'_>, node: &OnNode) -> bool {
        self.pool.peer.is_some()
            && self.pool.releases.contains(&node.server)
            && self.copies.is_empty()
            && !node.held.keep.pinned
            && node.projector.is_none()
            && at.usable.len() == 2
            && crate::model::magnitude::compatible(&node.settings)
    }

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

    async fn candidate(&self, at: &At<'_>, node: &OnNode) -> Option<Choice> {
        let peer = self.pool.peer.clone()?;
        let lease = peer.lease()?;
        if !self.eligible(at, node)
            || self
                .pool
                .retry
                .is_some_and(|(copy, when)| copy == node.held.copy && when > Instant::now())
        {
            return None;
        }
        let (layout, ram, gpu) = self.dimensions(node, lease.share).await?;
        choose(peer, layout, ram, gpu).await
    }

    pub(in crate::model::load) async fn paged_local(
        &mut self,
        at: &At<'_>,
        ask: &Ask<'_>,
        node: &OnNode,
    ) -> Result<bool, Cause> {
        if ask.reserve_bytes.is_some() || !self.eligible(at, node) {
            return Ok(false);
        }
        let Some((layout, ram, gpu)) = self.dimensions(node, self.policy_share).await else {
            return Ok(false);
        };
        let Some(plan) = layout.plan(ram, gpu, 0).filter(|p| p.deficit > 0) else {
            return Ok(false);
        };
        self.apply(at, node, (plan, None)).await?;
        Ok(true)
    }

    pub(in crate::model::load) async fn try_pool(
        &mut self,
        at: &At<'_>,
        ask: &Ask<'_>,
        node: &OnNode,
    ) -> Result<bool, Cause> {
        if ask.reserve_bytes.is_some() {
            return Ok(false);
        }
        let Some(choice) = self.candidate(at, node).await else {
            return Ok(false);
        };
        self.pool.trial = Some(ask.copy);
        let selected = self.compare(at, node, choice).await;
        self.pool.trial = None;
        if selected.is_ok() {
            self.publish_load(at, ask.copy);
            return Ok(true);
        }
        if self.copies.contains_key(&ask.copy) {
            return Err(Cause::MemoryBusy);
        }
        Ok(false)
    }

    async fn apply(
        &mut self,
        at: &At<'_>,
        node: &OnNode,
        (plan, session): (Plan, Option<Session>),
    ) -> Result<(), Cause> {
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

    async fn timed(
        &mut self,
        at: &At<'_>,
        node: &OnNode,
        placement: (Plan, Option<Session>),
    ) -> Result<Duration, Cause> {
        self.apply(at, node, placement).await?;
        let router = at.routers.get(&node.server).ok_or(Cause::CopyUnknown)?;
        let (elapsed, rate) = router
            .calibrate(node.held.copy)
            .await
            .ok_or(Cause::StartFailed)?;
        self.pool
            .current
            .as_mut()
            .ok_or(Cause::StartFailed)?
            .measured_tps = rate;
        tracing::info!(copy=%node.held.copy,elapsed_ms=elapsed.as_millis(),"Model placement benchmark");
        Ok(elapsed)
    }

    async fn baseline(
        &mut self,
        at: &At<'_>,
        node: &OnNode,
        plan: Plan,
    ) -> Result<Option<Duration>, Cause> {
        let copy = node.held.copy;
        if let Some(elapsed) = self.pool.baseline.as_ref().and_then(|b| b.get(copy, plan)) {
            return Ok(Some(elapsed));
        }
        let result = self.timed(at, node, (plan, None)).await;
        self.remove_trial(at, copy).await?;
        if let Ok(elapsed) = result {
            self.pool.baseline = Some(Baseline::new(copy, plan, elapsed));
        }
        Ok(result.ok())
    }

    async fn compare(&mut self, at: &At<'_>, node: &OnNode, choice: Choice) -> Result<(), Cause> {
        let local = match choice.local {
            Some(plan) => self.baseline(at, node, plan).await?,
            None => None,
        };
        let session = timeout(Duration::from_secs(35), async {
            probe(choice.peer).await?.reserve(choice.split.remote).await
        })
        .await
        .ok()
        .flatten();
        if let Some(session) = session {
            let result = self.timed(at, node, (choice.split, Some(session))).await;
            if let Ok(time) = result
                && wins(local, time)
                && !self.failed_peer()
            {
                return Ok(());
            }
            self.remove_trial(at, node.held.copy).await?;
        }
        self.pool.retry = Some((node.held.copy, Instant::now() + Duration::from_mins(10)));
        self.apply(at, node, (choice.local.ok_or(Cause::MemoryBusy)?, None))
            .await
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
