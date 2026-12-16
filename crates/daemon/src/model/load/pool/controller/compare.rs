//! Compare one challenger before publishing a copy. Recheck a split
//! after a confirmed local rejection, even when it was previously slower.
use super::{
    Ask, At, Attempt, Cause, Choice, Cost, Duration, Engine, Instant, Loads, OnNode, wins,
};
use tokio::time::timeout;

impl Loads {
    pub(super) async fn compare(
        &mut self,
        at: &At<'_>,
        ask: &Ask<'_>,
        run: (&OnNode, &mut Choice),
    ) -> Result<bool, Cause> {
        let (node, choice) = run;
        let measure = choice.competes() && !self.pool.retry.waiting(ask.copy, Instant::now());
        if choice.remote.is_some() && self.compare_split(at, node, choice).await? {
            return Ok(true);
        }
        if choice.challenge == Some(Engine::Paged) && self.compare_paging(at, node, choice).await? {
            return Ok(true);
        }
        if self.copies.contains_key(&ask.copy) {
            return Err(Cause::MemoryBusy);
        }
        let Some(local) = choice.local else {
            return Ok(false);
        };
        let worker =
            local.engine == Engine::Magnitude || choice.challenge == Some(Engine::Magnitude);
        if worker {
            if measure && (local.measured.is_none() || local.engine == Engine::Paged) {
                self.pool.sample = Some((choice.key, local.measured));
            }
            let outcome = self.try_offload(at, ask, node).await?;
            if outcome.ready() {
                return Ok(true);
            }
            if outcome == Attempt::Excluded {
                self.pool.history.exclude_worker(choice.key, Instant::now());
                if choice.paged.is_none() {
                    return self.after_rejection(at, ask, node).await;
                }
            } else if self.pool.sample.take().is_some() {
                self.pool.retry.defer(ask.copy, Instant::now());
            }
        }
        self.finish_local(at, ask, (node, choice, worker, measure))
            .await
    }

    async fn finish_local(
        &mut self,
        at: &At<'_>,
        ask: &Ask<'_>,
        (node, choice, worker, measure): (&OnNode, &Choice, bool, bool),
    ) -> Result<bool, Cause> {
        let Some(plan) = choice.paged else {
            return Ok(false);
        };
        let time = measure
            && self
                .pool
                .history
                .get(choice.key, Engine::Paged, Instant::now())
                .is_none();
        let loaded = self.start_paged(at, node, (choice.key, plan, time)).await;
        if loaded.is_ok() || !choice.magnitude || worker || !self.copies.is_empty() {
            return loaded.map(|_| true);
        }
        self.try_offload(at, ask, node).await.map(Attempt::ready)
    }

    // The original control negotiation expires after 15s. A worker launch
    // can take minutes. Recheck budgets and authorization on a new link.
    async fn after_rejection(
        &mut self,
        at: &At<'_>,
        ask: &Ask<'_>,
        node: &OnNode,
    ) -> Result<bool, Cause> {
        self.pool.sample = None;
        let Some(mut choice) = self.candidate(at, (ask, node), false).await else {
            return Ok(false);
        };
        if let Some(plan) = choice.paged {
            return self
                .start_paged(at, node, (choice.key, plan, false))
                .await
                .map(|_| true);
        }
        self.compare_split(at, node, &mut choice).await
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
        if choice.local.is_some_and(|base| base.measured.is_none()) {
            return Ok(false);
        }
        let started = Instant::now();
        if let Ok(Some(session)) = timeout(Duration::from_secs(23), link.reserve(plan.remote)).await
        {
            let loaded = self.apply(at, (node, None), (plan, Some(session))).await;
            if loaded.is_ok()
                && let Some(cost) = self.validated(at, node, started).await
            {
                if wins(choice.local, cost) {
                    tracing::info!(copy=%choice.key.copy,?cost,?plan,"Selected measured model split");
                    return Ok(true);
                }
                self.remove_trial(at, node.held.copy).await?;
                self.pool.retry.defer(node.held.copy, Instant::now());
                return Ok(false);
            }
            self.pool.note_warning(Instant::now());
            self.remove_trial(at, node.held.copy).await?;
        }
        self.pool.failed_split.defer(node.held.copy, Instant::now());
        Ok(false)
    }

    async fn validated(&mut self, at: &At<'_>, node: &OnNode, started: Instant) -> Option<Cost> {
        let router = at.routers.get(&node.server)?;
        if self.failed_peer() || !router.validate_split(node.held.copy).await || self.failed_peer()
        {
            return None;
        }
        let cost = self.measure(at, node.held.copy, started.elapsed()).await?;
        (!self.failed_peer()).then_some(cost)
    }
}
