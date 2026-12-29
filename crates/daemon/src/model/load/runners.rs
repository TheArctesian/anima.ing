//! C3-AUTO. Only demand loads can schedule an experiment. They never wait
//! for a benchmark. The periodic task gets a new device grant for each start.
pub(in crate::model) mod assets;
mod evidence;
mod idle;
mod pressure;
mod scope;
mod worker;
use super::{Ask, At, Loads, Memory, OnNode, Router};
use daemon_core::model_work::{
    cause::Cause,
    memory::{OnServer, keep::Keep},
};
use evidence::Results;
pub(super) use evidence::Trial;
use scope::Scope;
use std::time::{Duration, Instant};
use uuid::Uuid;
const GIB: u64 = 1 << 30;

struct Pending {
    server: Uuid,
    copy: Uuid,
    id: String,
    prepared: bool,
    primed: bool,
    results: Results,
    since: Instant,
}

#[derive(Default)]
pub(super) struct Trials {
    pending: Option<Pending>,
    resident: Option<(Uuid, String)>,
    retiring: Option<Uuid>,
}

impl Trials {
    pub(super) fn draining(&self, copy: Uuid) -> bool {
        self.retiring == Some(copy)
    }
    pub(super) fn due(&self, idle: bool) -> bool {
        idle && self
            .pending
            .as_ref()
            .is_some_and(|p| p.since.elapsed() < Duration::from_hours(12))
    }
    pub(super) fn cancel(&mut self, copy: Uuid) {
        if self.pending.as_ref().is_some_and(|p| p.copy == copy) {
            self.pending = None;
        }
    }
    pub(super) fn stopped(&mut self, server: Uuid) {
        if self.pending.as_ref().is_some_and(|p| p.server == server) {
            self.pending = None;
        }
    }
    fn queue(&mut self, node: &OnNode, id: String) {
        if self
            .pending
            .as_ref()
            .is_some_and(|p| p.id == id && p.since.elapsed() < Duration::from_hours(12))
        {
            return;
        }
        self.pending = Some(Pending {
            server: node.server,
            copy: node.held.copy,
            id,
            prepared: false,
            primed: false,
            results: Results::default(),
            since: Instant::now(),
        });
    }
}

impl Loads {
    async fn competitor(&self, at: &At<'_>, ask: &Ask<'_>) -> Option<(OnNode, Scope)> {
        if ask.keep.is_some()
            || ask.reserve_bytes.is_some()
            || !self.can_sample()
            || self.is_voice(ask.copy)
            || self.kept.contains_key(&ask.copy)
            || !self.cuda.contains_key(&ask.server)
        {
            return None;
        }
        let node = self.on_node(ask, Keep::default(), at).ok()?;
        let scope = Scope::read(self, at, &node).await?;
        Some((node, scope))
    }

    pub(super) async fn managed(&mut self, at: &At<'_>, ask: &Ask<'_>) -> Result<(), Cause> {
        let Some((node, scope)) = self.competitor(at, ask).await else {
            return self.load(at, ask).await;
        };
        let key = scope.id.clone();
        match evidence::decision(&self.folders.state, &key, at.now) {
            Some(true) => {
                let attempt = self.start_best(at, node, &scope);
                if matches!(
                    tokio::time::timeout(Duration::from_secs(60), attempt).await,
                    Ok(Some(()))
                ) {
                    return Ok(());
                }
                self.trials.cancel(ask.copy);
                evidence::remember(&self.folders.state, key, None, super::now());
                tracing::warn!(copy=%ask.copy,"Measured worker failed admission, retrying locally before dispatch");
                let memory = self.budget(self.policy_share).await;
                return self.load(&super::at(at.routers, &memory), ask).await;
            }
            Some(false) => {}
            None => {
                self.load(at, ask).await?;
                if self.resident.is_none() && !self.pool.tracks(ask.copy) {
                    self.trials.queue(&node, key);
                }
                return Ok(());
            }
        }
        self.load(at, ask).await
    }

    async fn start_best(&mut self, at: &At<'_>, mut node: OnNode, scope: &Scope) -> Option<()> {
        let copy = node.held.copy;
        let (mut worker, _) = worker::open(self, at, &node, scope).await?;
        let parent = at.routers.get(&node.server)?;
        if !worker.healthy(&parent.key).await {
            return None;
        }
        let entry = worker.address(node.server)?;
        if !self
            .publication
            .as_ref()?
            .worker((node.server, &parent.key), copy, entry)
        {
            return None;
        }
        node.held.state = OnServer::Ready;
        node.held.parts = vec![(Memory::Main, scope.ram), (Memory::Gpu(0), scope.gpu)];
        node.held.reserved = scope.ram + scope.gpu;
        node.held.used_at = super::now();
        node.decodes = worker.usage().decodes;
        self.trials.resident = Some((copy, scope.id.clone()));
        self.resident = Some(worker);
        self.copies.insert(copy, node);
        tracing::info!(%copy,engine="rustingstrata",reason="faster measured local service within first-text limit","Local model ready");
        Some(())
    }

    pub(super) fn remove_resident(&mut self, copy: Uuid) {
        if self.resident.as_ref().is_some_and(|r| r.copy == copy) {
            self.trials.retiring = None;
            self.runner_ended(copy, false);
            self.resident = None;
        }
    }
    pub(super) fn withdraw(&mut self, copy: Uuid) {
        if !self
            .resident
            .as_ref()
            .is_some_and(|w| w.strata && w.copy == copy)
        {
            return;
        }
        self.runner_ended(copy, true);
        self.trials.retiring = Some(copy);
        if let Some(node) = self.copies.get_mut(&copy) {
            node.held.state = OnServer::Unloading;
            if let Some(address) = self.publication.as_ref() {
                address.forget(node.server, copy);
            }
        }
    }

    pub(super) async fn inspect_resident(&mut self, at: &At<'_>) {
        let Some(worker) = self.resident.as_ref().filter(|w| w.strata) else {
            return;
        };
        let copy = worker.copy;
        let Some(node) = self.copies.get(&copy) else {
            return;
        };
        if !self.trials.draining(copy)
            && pressure::within(worker.running.leader.pid, &node.held.parts).await
        {
            return;
        }
        let active = worker.usage().in_progress;
        self.withdraw(copy);
        if active == 0 {
            self.drop_copy(copy, false, at.now);
        }
    }

    pub(super) fn runner_ended(&mut self, copy: Uuid, failed: bool) {
        if self
            .trials
            .resident
            .as_ref()
            .is_some_and(|(c, _)| *c == copy)
            && let Some((_, id)) = self.trials.resident.take()
            && failed
        {
            evidence::remember(&self.folders.state, id, None, super::now());
        }
    }
}

#[cfg(test)]
mod live;
