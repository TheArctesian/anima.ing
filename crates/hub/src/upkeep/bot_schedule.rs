//! The schedule of bots of Code (THR-264 to THR-266, task TH190), with the facts of a node that
//! the domains of the hub hold: the daemon that reports (`metrics`, MET-018), "takes work"
//! (`jobs`, USE-004), "Threads may start here" (`agent_threads`, TH33) and the limit windows of
//! the account of a program (`agent_usage`, TH180, THR-276). This file only reads and hands them
//! over; the rules are in `bots::schedule` and `bots::runs`.

use std::{collections::HashMap, sync::Arc};

use anima_hub::{
    clock::Clock,
    fleet::{
        agent_threads, agent_usage,
        bots::{
            model::Program,
            schedule::{
                Node, NodeUnreadable, Nodes, SCHEDULE_EVERY, Start, Ticking, Window, tick_schedules,
            },
        },
        devices::{DeviceWork, WorkStates},
        metrics,
    },
    ids::DeviceId,
    schema::Dependencies,
    work::jobs::MachineWork,
};
use async_trait::async_trait;
use daemon_core::agent_usage::Source;
use sqlx::PgPool;
use tokio::task::JoinHandle;

/// Starts the schedule of the bots.
pub fn spawn(dependencies: &Dependencies) -> JoinHandle<()> {
    let ticking = Ticking {
        pool: dependencies.pool.clone(),
        bus: dependencies.bus.clone(),
        nodes: dependencies.bot_nodes.clone(),
        started: dependencies.clock.now(),
    };
    tick_schedules(ticking, dependencies.clock.clone(), SCHEDULE_EVERY)
}

/// The facts of the nodes, for the schedule, the runs of the bots and `runBot` (TH193).
pub fn node_facts(pool: &PgPool, clock: &Arc<dyn Clock>) -> Arc<dyn Nodes> {
    Arc::new(NodeFacts {
        db: pool.clone(),
        work: MachineWork::new(pool.clone(), clock.clone()),
    })
}

/// Reads the facts of a node from the domains that hold them.
struct NodeFacts {
    db: PgPool,
    work: MachineWork,
}

fn unreadable(error: impl std::error::Error + Send + Sync + 'static) -> NodeUnreadable {
    NodeUnreadable(Arc::new(error))
}

/// "Takes work": on at the machine, on in the hub and not held off (USE-004, K10 Section 3).
fn takes_work(work: &HashMap<DeviceId, DeviceWork>, device: DeviceId) -> Option<bool> {
    work.get(&device)
        .map(|work| work.on_at_machine && work.on_in_hub && work.held_off_until.is_none())
}

#[async_trait]
impl Nodes for NodeFacts {
    async fn node(&self, device: DeviceId, start: Start<'_>) -> Result<Node, NodeUnreadable> {
        let stale = metrics::stale_daemons(&self.db, &[device])
            .await
            .map_err(unreadable)?;
        let silent_since = metrics::stale_since(&self.db, device)
            .await
            .map_err(unreadable)?;
        let work = self.work.work_of(&[device]).await.map_err(unreadable)?;
        let offer = (start.project.into(), start.folder, start.program.as_str());
        let threads_here = agent_threads::threads_here(&self.db, device, offer)
            .await
            .map_err(unreadable)?;
        Ok(Node {
            up: !stale.contains(&device),
            takes_work: takes_work(&work, device),
            threads_here,
            silent_since,
        })
    }

    async fn windows(
        &self,
        device: DeviceId,
        program: Program,
    ) -> Result<Vec<Window>, NodeUnreadable> {
        let reports = agent_usage::accounts::list(&self.db)
            .await
            .map_err(unreadable)?;
        let source = Source::parse(program.as_str());
        let account = agent_usage::accounts::grouped(reports)
            .into_iter()
            .find(|group| Some(group.source) == source && group.devices.contains(&device));
        Ok(account
            .map_or_else(Vec::new, |group| group.limits)
            .into_iter()
            .map(|limit| Window {
                reached: limit.reached,
                resets_at: limit.resets_at,
            })
            .collect())
    }

    async fn gives_lead_tools(&self, device: DeviceId) -> Result<bool, NodeUnreadable> {
        agent_threads::gives_lead_tools(&self.db, device)
            .await
            .map_err(unreadable)
    }
}
