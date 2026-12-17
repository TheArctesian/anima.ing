//! Time cold launch once. The fixed samples include transfer during generation.
use super::{At, Choice, Cost, Engine, Loads, OnNode, Placements, Plan, Snapshot};
use crate::model::{load::Router, magnitude::Resident};
use daemon_core::model_work::cause::Cause;
use std::time::{Duration, Instant};
use tokio::time::timeout;
use uuid::Uuid;

impl Placements {
    pub(in crate::model::load) async fn sample_worker(
        &mut self,
        worker: &Resident,
        startup: Duration,
    ) -> bool {
        let Some((key, incumbent)) = self.sample.take().filter(|(k, _)| k.copy == worker.copy)
        else {
            return true;
        };
        let Some(router) = Router::new(worker.port, worker.running.key.clone()) else {
            self.retry.defer(worker.copy, Instant::now());
            return incumbent.is_none();
        };
        let Some(timing) = timeout(Duration::from_secs(30), router.calibrate(&worker.model))
            .await
            .ok()
            .flatten()
        else {
            self.retry.defer(worker.copy, Instant::now());
            return incumbent.is_none();
        };
        let cost = Cost {
            startup,
            request: timing.elapsed,
            first: Some(timing.first),
        };
        tracing::info!(copy=%key.copy,?cost,decode_tps=timing.decode,"Measured local Magnitude placement");
        self.history
            .remember((key, Engine::Magnitude), cost, Instant::now());
        // Keep the same tie break as Local::best. The trial cannot be
        // published until the comparison has succeeded.
        incumbent.is_none_or(|paged| !paged.improves(cost))
    }
}

impl Loads {
    pub(super) async fn measure(
        &mut self,
        at: &At<'_>,
        copy: Uuid,
        startup: Duration,
    ) -> Option<Cost> {
        let p = self.pool.current.as_ref()?;
        let router = at.routers.get(&self.copies.get(&copy)?.server)?;
        let limit = if p.session.is_none() {
            Duration::from_secs(30)
        } else {
            Duration::from_secs(90)
        };
        let timing = timeout(limit, router.calibrate(&copy.to_string()))
            .await
            .ok()??;
        let cost = Cost {
            startup,
            request: timing.elapsed,
            first: Some(timing.first),
        };
        self.pool.current.as_mut()?.measured_tps = timing.decode;
        tracing::info!(%copy,?cost,decode_tps=timing.decode,"Measured llama.cpp placement");
        Some(cost)
    }
}

impl Loads {
    pub(super) async fn start_paged(
        &mut self,
        at: &At<'_>,
        node: &OnNode,
        (key, plan, measure): (Snapshot, Plan, bool),
    ) -> Result<Option<Cost>, Cause> {
        let started = Instant::now();
        self.apply(at, (node, None), (plan, None)).await?;
        if !measure {
            return Ok(None);
        }
        let cost = self.measure(at, key.copy, started.elapsed()).await;
        if let Some(timing) = cost {
            self.pool
                .history
                .remember((key, Engine::Paged), timing, Instant::now());
        } else {
            self.pool.retry.defer(key.copy, Instant::now());
        }
        Ok(cost)
    }

    // Only after a previous cold start actually measured Magnitude. Never
    // displace the live worker or test both challengers during one load.
    pub(super) async fn compare_paging(
        &mut self,
        at: &At<'_>,
        node: &OnNode,
        choice: &Choice,
    ) -> Result<bool, Cause> {
        let (Some(local), Some(plan)) = (choice.local, choice.paged) else {
            return Ok(false);
        };
        let Some(worker) = local.measured.filter(|_| local.engine == Engine::Magnitude) else {
            return Ok(false);
        };
        match self.start_paged(at, node, (choice.key, plan, true)).await {
            Ok(Some(cost)) if cost.improves(worker) => return Ok(true),
            // A valid losing measurement is still useful. Do not defer the
            // next peer comparison until both local observations expire.
            Ok(Some(_)) => {}
            _ => self.pool.retry.defer(choice.key.copy, Instant::now()),
        }
        self.remove_trial(at, choice.key.copy).await?;
        Ok(false)
    }
}
