//! Run the container work of the hub (K10 Section 6.4). On Anima OS the source owner sends the claim
//! for both; each other computer has the loop of [`run`].
mod adopted_list;
mod apply;
pub(super) mod claim;
mod execution;
mod follow;
#[cfg(test)]
mod frames;
mod journal;
pub(super) mod node;
mod reports;
#[cfg(all(test, target_os = "linux"))]
mod tests;

use std::{
    io,
    sync::{Arc, Mutex},
};

use anima_applications_wire::AdoptedList;
use chrono::Utc;
use daemon_core::wire::{DaemonToken, Held, Lease, WorkState, WorkType};
use serde_json::Value;
use tokio::task::JoinSet;

use crate::{
    applications::{Client, identity},
    config::home::Home,
    hub::answer::Answer,
};

use self::{
    adopted_list::AdoptedReport,
    execution::{Authority, relinquished},
    journal::Journal,
};
use super::HubTarget;

pub(super) use node::run;

type State = Arc<Mutex<Journal>>;

pub(super) struct Hosting {
    client: Arc<Client>,
    journal: State,
    commands: JoinSet<()>,
    delivery: JoinSet<()>,
    adopted: AdoptedReport,
    follows: follow::Follows,
}

impl Hosting {
    pub(super) async fn open(home: &Home, target: &HubTarget) -> Option<Self> {
        let client = Client::enrolled(&target.origin, target.device).await?;
        Self::with(client, home, target.device)
    }

    fn with(client: Client, home: &Home, device: uuid::Uuid) -> Option<Self> {
        let journal = Journal::open(home, device, client.journal_origin().to_owned())
            .map_err(|_| {
                tracing::warn!("Hosting work journal could not be opened.");
            })
            .ok()?;
        follow::protect_process();
        Some(Self {
            client: Arc::new(client),
            journal: Arc::new(Mutex::new(journal)),
            commands: JoinSet::new(),
            delivery: JoinSet::new(),
            adopted: AdoptedReport::default(),
            follows: follow::Follows::default(),
        })
    }

    pub(super) async fn current(&self) -> bool {
        self.client.current().await
    }

    pub(super) fn holds(&self) -> Vec<Held> {
        let mut held = self
            .journal
            .lock()
            .map_or_else(|_| Vec::new(), |journal| journal.holds());
        held.extend(self.follows.holds());
        held
    }

    /// The member `publicPorts` of the claim (K10 Section 4, version 0.8).
    pub(super) async fn public_ports(&self) -> Vec<daemon_core::wire::PublicPort> {
        self.client.public_ports().await
    }

    /// The member `graphicsProcessors` of the claim (K10 Section 4, version 0.12).
    pub(super) async fn graphics_processors(&self) -> Option<daemon_core::wire::Switch> {
        self.client.graphics_processors().await
    }

    pub(super) async fn available(&self) -> Vec<WorkType> {
        let room = self
            .journal
            .lock()
            .is_ok_and(|journal| journal.has_room(Utc::now()));
        let (actions, apply, follows) =
            tokio::join!(self.client.paired(), self.client.supports_apply(), async {
                follow::private_process() && self.client.supports_follow().await
            });
        let (actions, apply) = (actions && room, apply && room);
        [
            actions.then_some(WorkType::ContainerAction),
            follows.then_some(WorkType::ContainerFollow),
            apply.then_some(WorkType::ApplicationApply),
            // A program that applies a managed application also brings one back (H19).
            apply.then_some(WorkType::ApplicationBack),
            // A program that applies a managed application also removes one (H6).
            apply.then_some(WorkType::ApplicationRemove),
            // The same program removes what no application uses (H11, K10 Section 6.4.10).
            apply.then_some(WorkType::DockerPrune),
            // It also runs an adopted project in place (H16, R-823).
            apply.then_some(WorkType::AdoptedApply),
        ]
        .into_iter()
        .flatten()
        .collect()
    }

    /// The list of adopted projects that this claim carries, if it is due (K10 Section 7).
    pub(super) async fn adopted_due(&mut self) -> Option<AdoptedList> {
        let now = tokio::time::Instant::now();
        if self.adopted.ask_due(now) {
            let list = self.client.adopted().await.ok();
            self.adopted.asked(list, now);
        }
        self.adopted.due(now)
    }

    pub(super) fn adopted_answered<T>(&mut self, list: AdoptedList, answer: &Answer<T>) {
        self.adopted
            .answered(list, answer, tokio::time::Instant::now());
    }

    /// Applications is off in this claim, so the hub forgets the list.
    pub(super) fn adopted_off(&mut self) {
        self.adopted.forget();
    }

    pub(super) fn submit(&mut self, target: &HubTarget, token: Arc<DaemonToken>, item: Value) {
        let Ok(held) = identity(&item) else { return };
        let Ok(lease) = serde_json::from_value::<Lease>(item["lease"].clone()) else {
            return;
        };
        let authority = Authority {
            hub: target.hub.clone(),
            token,
        };
        if item["type"] == "container_follow" {
            self.follows
                .start(self.client.clone(), authority, (held, lease, item));
            return;
        }
        if lease.until <= Utc::now()
            || !write(&self.journal, |journal| journal.reserve(held, Utc::now()))
        {
            return;
        }
        self.commands.spawn(execution::run(
            self.journal.clone(),
            self.client.clone(),
            authority,
            (held, item),
        ));
    }

    pub(super) fn tick(&mut self, target: &HubTarget, token: &Arc<DaemonToken>) {
        self.follows.tick();
        while let Some(result) = self.commands.try_join_next() {
            if result.is_err() {
                tracing::warn!("A host action ended without a report; it will not be restarted.");
            }
        }
        let _ = self.delivery.try_join_next();
        if self.delivery.is_empty()
            && self
                .journal
                .lock()
                .is_ok_and(|journal| journal.pending().next().is_some())
        {
            let authority = Authority {
                hub: target.hub.clone(),
                token: token.clone(),
            };
            self.delivery.spawn(drain(self.journal.clone(), authority));
        }
    }
}

type Pending = (
    Held,
    daemon_core::wire::WorkReport,
    bool,
    Option<daemon_core::wire::application_configuration::Projection>,
);

async fn drain(state: State, authority: Authority) {
    let pending: Vec<Pending> = match state.lock() {
        Ok(journal) => journal.pending().collect(),
        Err(_) => return,
    };
    for result in pending {
        deliver(&state, &authority, result).await;
    }
}

async fn deliver(
    state: &State,
    authority: &Authority,
    (held, mut report, finishing, mut configuration): Pending,
) {
    if report.state == WorkState::Done && !finishing {
        let phase = reports::phase(held, WorkState::Finishing);
        match reports::send(&authority.hub, &authority.token, &phase).await {
            Answer::Accepted(reply) => {
                if let Some(stop) = reply.stop {
                    let seconds = report.result.as_ref().map_or(0, |result| result.seconds);
                    report = reports::stopped(held, stop.reason, seconds);
                    configuration = None;
                }
                if !write(state, |journal| journal.finished(held, report.clone())) {
                    return;
                }
            }
            Answer::Refused(code) if relinquished(code) => {
                write(state, |journal| journal.settle(held, Utc::now()));
                return;
            }
            _ => return,
        }
    }
    match reports::send_with_configuration(
        &authority.hub,
        &authority.token,
        (&report, configuration.as_ref()),
    )
    .await
    {
        Answer::Accepted(_) => {
            write(state, |journal| journal.settle(held, Utc::now()));
        }
        Answer::Refused(code) if relinquished(code) => {
            write(state, |journal| journal.settle(held, Utc::now()));
        }
        _ => (),
    }
}

fn write(state: &State, change: impl FnOnce(&mut Journal) -> io::Result<()>) -> bool {
    let saved = state
        .lock()
        .is_ok_and(|mut journal| change(&mut journal).is_ok());
    if !saved {
        tracing::warn!("Hosting work journal did not confirm a transition.");
    }
    saved
}
