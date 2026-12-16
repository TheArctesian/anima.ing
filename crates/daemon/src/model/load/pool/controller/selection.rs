//! Admission is side-effect free. Elect one local baseline before a remote trial.
use super::super::history::{Engine, Link, Local, Snapshot};
use super::{Ask, At, Loads, Memory, OnNode, Plan, Probe};
use crate::model::{cycle::bandwidth, magnitude};
use std::time::{Duration, Instant};
use tokio::time::timeout;

pub(super) struct Choice {
    pub key: Snapshot,
    pub paged: Option<Plan>,
    pub magnitude: bool,
    pub local: Option<Local>,
    pub remote: Option<(Probe, Plan)>,
}

impl Choice {
    pub fn competes(&self) -> bool {
        self.remote.is_some() || (self.magnitude && self.paged.is_some())
    }
}

impl Loads {
    pub(super) fn eligible(&self, at: &At<'_>, ask: &Ask<'_>, node: &OnNode) -> bool {
        ask.reserve_bytes.is_none()
            && self.pool.releases.contains(&node.server)
            && self.cuda.contains_key(&node.server)
            && self.copies.is_empty()
            && !node.held.keep.pinned
            && node.projector.is_none()
            && at.usable.len() == 2
            && magnitude::compatible(&node.settings)
    }

    pub(super) async fn candidate(
        &mut self,
        at: &At<'_>,
        ask: &Ask<'_>,
        node: &OnNode,
    ) -> Option<Choice> {
        let (layout, ram, gpu) = self.dimensions(node, self.policy_share).await?;
        let key = Snapshot {
            server: node.server,
            copy: ask.copy,
            share: self.policy_share,
            ram,
            gpu,
        };
        let paged = layout.plan(ram, gpu, 0);
        if paged.is_some_and(|p| p.deficit == 0) {
            return None;
        }
        let magnitude = self.offload_candidate(at, ask, node);
        let now = Instant::now();
        let observed = |engine| Local {
            engine,
            measured: self.pool.history.get(key, engine, now),
        };
        let local = Local::best(
            paged.map(|_| observed(Engine::Paged)),
            magnitude.then(|| observed(Engine::Magnitude)),
        );
        let mut choice = Choice {
            key,
            local,
            paged,
            magnitude,
            remote: None,
        };
        if let Some((link, pair_ram, pair_gpu)) = self.link(key, now).await {
            let sample = bandwidth::cached(&self.folders.state);
            let measured = Link {
                rtt: link.rtt,
                transfer: link.transfer,
                disk: sample.and_then(|s| s.disk_bytes_per_second),
            };
            let plans = layout.candidates(pair_ram, pair_gpu, link.capacity);
            if let Some(plan) = measured.challenger(&plans, local) {
                choice.remote = Some((link, plan));
            }
        }
        Some(choice)
    }

    async fn link(&mut self, key: Snapshot, now: Instant) -> Option<(Probe, u64, u64)> {
        let peer = self.pool.peer.clone()?;
        let lease = peer.lease()?;
        if self.pool.retry.waiting(key.copy, now) || self.pool.offline.waiting(lease.peer, now) {
            return None;
        }
        let budget = self.budget(lease.share.min(self.policy_share)).await;
        let Ok(Some(link)) = timeout(Duration::from_secs(12), Probe::connect(peer)).await else {
            self.pool.offline.defer(lease.peer, Instant::now());
            return None;
        };
        Some((
            link,
            key.ram.min(*budget.get(&Memory::Main)?),
            key.gpu.min(*budget.get(&Memory::Gpu(0))?),
        ))
    }
}
