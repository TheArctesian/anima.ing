//! Idle comparisons always yield to a real order. A fresh policy permit
//! starts at most one process. Unpublished trials never become a live copy.
use super::{
    Ask, At, Duration, Instant, Loads, OnNode, Pending, Scope, Trial, assets, evidence, worker,
};
use crate::model::load::{now, steps::By};
use daemon_core::model_work::{memory::OnServer, settings::ServerSettings};
use std::sync::atomic::{AtomicBool, Ordering};

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
enum Progress {
    Interrupted,
    Failed,
    Incompatible,
    Advanced,
}

#[derive(Debug, PartialEq, Eq)]
enum Step {
    Fetch,
    Prime,
    Baseline,
    Challenger,
    Complete,
}

impl Pending {
    fn incorrect(&self) {
        tracing::info!(copy=%self.copy,"Retaining the managed router after an incorrect reference answer");
    }
    fn step(&self) -> Step {
        if !self.prepared {
            return Step::Fetch;
        }
        if !self.primed {
            return Step::Prime;
        }
        match self.results.base.len() + self.results.challenger.len() {
            0 | 3 | 4 => Step::Baseline,
            1 | 2 | 5 => Step::Challenger,
            _ => Step::Complete,
        }
    }
}

async fn preempt(stop: &AtomicBool) {
    while !stop.load(Ordering::Acquire) {
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
}

impl Loads {
    pub(in crate::model::load) async fn qualify_idle(
        &mut self,
        at: &At<'_>,
        stop: &AtomicBool,
        revoked: impl Future<Output = ()>,
    ) {
        if !self.trials.due(self.can_sample()) || stop.load(Ordering::Acquire) {
            return;
        }
        let Some(mut pending) = self.trials.pending.take() else {
            return;
        };
        let settings = ServerSettings {
            context_tokens: Some(4096),
            ..ServerSettings::default()
        };
        let ask = Ask {
            copy: pending.copy,
            server: pending.server,
            settings: &settings,
            reserve_bytes: None,
            keep: None,
            voice: false,
        };
        let Some((node, scope)) = self.competitor(at, &ask).await else {
            return;
        };
        if pending.id != scope.id || stop.load(Ordering::Acquire) {
            return;
        }
        let copy = ask.copy;
        let phase = pending.step();
        self.pool.trial = Some(copy);
        let progress = self
            .run_trial((at, stop), (&mut pending, node, &scope), revoked)
            .await;
        self.cleanup_trial(at, copy, progress == Progress::Interrupted)
            .await;
        self.pool.trial = None;
        if !self.can_sample() {
            return;
        }
        tracing::debug!(copy=%pending.copy,?phase,?progress,"Local runner comparison");
        self.finish_trial(pending, progress);
    }

    fn finish_trial(&mut self, pending: Pending, progress: Progress) {
        let copy = pending.copy;
        match progress {
            Progress::Incompatible => {
                pending.incorrect();
                evidence::remember(
                    &self.folders.state,
                    pending.id,
                    Some(evidence::Results::default()),
                    now(),
                );
            }
            Progress::Failed => {
                evidence::remember(&self.folders.state, pending.id, None, now());
            }
            Progress::Advanced if pending.step() == Step::Complete => {
                let chosen = pending.results.wins();
                tracing::info!(%copy,rustingstrata=chosen,"Compared local service time and first text");
                evidence::remember(
                    &self.folders.state,
                    pending.id,
                    Some(pending.results),
                    now(),
                );
            }
            Progress::Interrupted | Progress::Advanced => self.trials.pending = Some(pending),
        }
    }

    async fn run_trial(
        &mut self,
        (at, stop): (&At<'_>, &AtomicBool),
        trial: (&mut Pending, OnNode, &Scope),
        revoked: impl Future<Output = ()>,
    ) -> Progress {
        let measured = async {
            super::pressure::cool().await?;
            self.advance(at, trial, stop).await
        };
        tokio::select! {
            biased;
            () = preempt(stop) => Progress::Interrupted,
            () = super::pressure::tight() => Progress::Failed,
            () = revoked => Progress::Interrupted,
            result = tokio::time::timeout(Duration::from_mins(9), measured) => {
                result.ok().flatten().unwrap_or(Progress::Failed)
            }
        }
    }

    async fn cleanup_trial(&mut self, at: &At<'_>, copy: uuid::Uuid, interrupted: bool) {
        if self.copies.contains_key(&copy) {
            let wait = if interrupted { 2 } else { 10 };
            let _ =
                tokio::time::timeout(Duration::from_secs(wait), self.unload_one(at, copy, false))
                    .await;
            if let Some(held) = self.copies.get_mut(&copy) {
                held.held.state = OnServer::Unloading;
            }
        }
    }

    async fn advance(
        &mut self,
        at: &At<'_>,
        (p, node, scope): (&mut Pending, OnNode, &Scope),
        stop: &AtomicBool,
    ) -> Option<Progress> {
        let started = Instant::now();
        match p.step() {
            Step::Fetch => {
                assets::prepare(&self.folders.state, self.cuda.get(&node.server)?).await?;
                p.prepared = true;
            }
            Step::Prime | Step::Challenger => {
                let (mut worker, api) = worker::open(self, at, &node, scope).await?;
                let pid = worker.running.leader.pid;
                let measure = async {
                    let trial = if p.primed {
                        Some(api.benchmark(p.copy, started).await?)
                    } else {
                        None
                    };
                    api.quality(p.copy).await?;
                    worker::verified(&mut worker, scope).await?;
                    Some((api.references(p.copy).await?, trial))
                };
                let (correct, trial) = tokio::select! {
                    ok = measure => ok?,
                    () = super::pressure::watch(pid, scope) => return None,
                };
                super::pressure::cool().await?;
                if !correct {
                    return Some(Progress::Incompatible);
                }
                if let Some(trial) = trial {
                    p.results.challenger.push(trial);
                }
                p.primed = true;
            }
            Step::Baseline => {
                let trial = self.baseline(at, node, (started, stop)).await?;
                super::pressure::cool().await?;
                p.results.base.push(trial);
            }
            Step::Complete => return None,
        }
        Some(Progress::Advanced)
    }

    async fn baseline(
        &mut self,
        at: &At<'_>,
        node: OnNode,
        (started, stop): (Instant, &AtomicBool),
    ) -> Option<Trial> {
        let copy = node.held.copy;
        let router = at.routers.get(&node.server)?;
        self.load_one(at, node, &By::Return(stop)).await.ok()?;
        let trial = router.benchmark(copy, started).await?;
        router.smoke(copy).await?;
        router.draft_test(copy).await?;
        router.quality(copy).await?;
        Some(trial)
    }
}

#[cfg(test)]
mod tests;
