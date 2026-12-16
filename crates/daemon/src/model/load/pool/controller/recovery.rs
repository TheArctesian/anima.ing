//! A pressure warning drains at a request boundary. Once a link is dead
//! there is no stream to preserve. Never replay its prompt.
use super::{At, Loads, OnNode, Placements};
use daemon_core::model_work::memory::OnServer;
use std::{
    sync::atomic::{AtomicBool, Ordering},
    time::{Duration, Instant},
};
use uuid::Uuid;

pub(super) struct Return<'a> {
    pub waiting: &'a AtomicBool,
    until: Instant,
}

impl Return<'_> {
    pub fn allowed(&self, now: Instant) -> bool {
        now < self.until && !self.waiting.load(Ordering::Acquire)
    }
}

impl Placements {
    fn over_budget(&mut self, copy: Uuid, excess: bool, now: Instant) -> bool {
        if !excess {
            self.pressure = None;
            return false;
        }
        if let Some((id, since)) = self.pressure
            && id == copy
        {
            return now.saturating_duration_since(since) >= Duration::from_secs(15);
        }
        self.pressure = Some((copy, now));
        false
    }
}

impl Loads {
    async fn draining(&mut self, at: &At<'_>, permitted: bool, now: Instant) -> Option<OnNode> {
        let p = self.pool.current.as_ref()?;
        let copy = p.copy;
        let node = self.copies.get(&copy)?.clone();
        let router = at.routers.get(&node.server)?;
        let dead = p.session.as_ref().is_some_and(super::Session::lost);
        let warning = p.session.as_ref().is_some_and(super::Session::draining);
        let excess = node
            .held
            .parts
            .iter()
            .any(|(m, n)| at.usable.get(m).is_some_and(|available| n > available));
        let pressure = self.pool.over_budget(copy, excess, now);
        if !dead {
            if !warning && (!pressure || node.held.keep.pinned || !permitted) {
                return None;
            }
            if !matches!(node.held.state, OnServer::Ready | OnServer::Active)
                || router.usage(copy).await?.in_progress != 0
            {
                return None;
            }
        }
        tracing::warn!(%copy,dead,warning,pressure,"Draining model placement");
        Some(node)
    }

    // Run before observe() drops a placement after a router failure.
    pub(in crate::model::load) async fn recover(
        &mut self,
        at: &At<'_>,
        permitted: bool,
        waiting: &AtomicBool,
    ) {
        let now = Instant::now();
        let grant = Return {
            waiting,
            until: now + Duration::from_secs(15),
        };
        let Some(node) = self.draining(at, permitted, now).await else {
            return;
        };
        let copy = node.held.copy;
        let pinned = node.held.keep.pinned;
        self.pool.retry = Some((copy, Instant::now() + Duration::from_mins(10)));
        if !self.unload_one(at, copy, pinned).await
            || !permitted
            || pinned
            || !self.copies.is_empty()
            || !grant.allowed(Instant::now())
        {
            return;
        }
        let Some((layout, ram, gpu)) = self.dimensions(&node, self.policy_share).await else {
            return;
        };
        if let Some(local) = layout.plan(ram, gpu, 0)
            && let Err(cause) = self.apply(at, (&node, Some(grant)), (local, None)).await
        {
            tracing::warn!(%copy,?cause,"Local recovery deferred until next request");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn v1_replay_expired_or_preempted_recovery_cannot_launch() {
        let waiting = AtomicBool::new(false);
        let now = Instant::now();
        let grant = Return {
            waiting: &waiting,
            until: now + Duration::from_secs(15),
        };
        assert!(grant.allowed(now));
        assert!(!grant.allowed(grant.until));
        waiting.store(true, Ordering::Release);
        assert!(!grant.allowed(now));
    }

    #[test]
    fn v1_replay_transient_pressure_never_replans_another_copy() {
        let mut pool = Placements::default();
        let a = Uuid::nil();
        let b = Uuid::from_u128(1);
        let mut now = Instant::now();
        let step = Duration::from_secs(15);
        assert!(!pool.over_budget(a, true, now));
        now += step;
        assert!(!pool.over_budget(a, false, now));
        assert!(!pool.over_budget(a, true, now));
        now += step;
        assert!(!pool.over_budget(b, true, now));
        now += step;
        assert!(pool.over_budget(b, true, now));
    }
}
