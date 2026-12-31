//! Recover enrolled source work, report leases and deliver verified artifacts.
use super::{HubTarget, hosting};
use crate::{
    config::{home::Home, origin::Reach},
    hub::{answer::Answer, link_identity::LinkIdentity},
    source_work::{Coordinator, Transfer},
    token_store::Credential,
};
use anima_os_maintenance::restart_locks::RestartLock;
use chrono::Utc;
use daemon_core::wire::RefusalCode;
use daemon_core::{artifact::Receipt, wire::DaemonToken};
use std::time::Duration;
use tokio::task::JoinSet;
use uuid::Uuid;
mod checkout;
pub(super) mod claiming;

pub(super) async fn run(home: Home, target: HubTarget) {
    if std::env::var("ANIMA_MANAGED_CODE").as_deref() != Ok("1") {
        return;
    }
    let source = match target.origin.reach() {
        Reach::Https(_) => {
            let Ok(owner) = Coordinator::open(&home, target.device, &target.origin) else {
                tracing::warn!("Source-work journal could not be opened; recovery is unavailable.");
                return;
            };
            Some(owner)
        }
        Reach::LinkSocket(_) => None,
        Reach::OwnLinkSocket => return,
    };
    recover(source, target, &home).await;
}

async fn recover(mut source: Option<Coordinator>, target: HubTarget, home: &Home) {
    let mut hosting = None;
    let mut ticks = tokio::time::interval(Duration::from_secs(5));
    ticks.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
    let mut cadence = Cadence {
        cursor: 0,
        next_claim: tokio::time::Instant::now(),
    };
    let mut delivery = Delivery::default();
    loop {
        tokio::select! {
            biased;
            completed = delivery.uploads.task.join_next(), if delivery.uploads.active.is_some() => {
                delivery.uploads.received(source.as_mut(), completed).await;
            }
            _ = ticks.tick() => {
                if cadence.tick((&mut source, &mut hosting), (&target, home), &mut delivery).await.is_err() {
                    tracing::warn!("Work journal requires reopening; recovery stopped.");
                    return;
                }
            }
        }
    }
}

struct Cadence {
    cursor: usize,
    next_claim: tokio::time::Instant,
}

impl Cadence {
    async fn tick(
        &mut self,
        (source, hosting): (&mut Option<Coordinator>, &mut Option<hosting::Hosting>),
        (target, home): (&HubTarget, &Home),
        delivery: &mut Delivery,
    ) -> Result<(), crate::source_work::Error> {
        let now = tokio::time::Instant::now();
        let claim_due = now >= self.next_claim;
        if claim_due {
            self.next_claim = now + Duration::from_secs(10);
            if source.is_none() {
                *source = open_link(target, home).await;
            }
            if hosting.is_none() {
                *hosting = hosting::Hosting::open(home, target).await;
            }
        }
        let mut current = source.as_mut();
        if let Some(owner) = current.as_deref()
            && !owner.current().await
        {
            current = None;
            delivery.uploads.task.abort_all();
        }
        if claim_due {
            claiming::poll(current.as_deref_mut(), target, hosting.as_mut()).await?;
        }
        if let Some(owner) = current {
            step(owner, target, &mut self.cursor, delivery).await?;
        }
        Ok(())
    }
}

async fn open_link(target: &HubTarget, home: &Home) -> Option<Coordinator> {
    let observed = LinkIdentity::observe(&target.origin).await?;
    Coordinator::open_link(home, target.device, observed)
        .inspect_err(|error| {
            tracing::warn!(%error, "Private-link source work could not open its journal.");
        })
        .ok()
}

async fn step(
    owner: &mut Coordinator,
    target: &HubTarget,
    cursor: &mut usize,
    delivery: &mut Delivery,
) -> Result<(), crate::source_work::Error> {
    let executions = owner.executions()?;
    if executions.is_empty() {
        owner.prune(cursor, Utc::now()).await?;
        return Ok(());
    }
    *cursor %= executions.len();
    let execution = executions[*cursor];
    *cursor += 1;
    let next = if owner.reconcile_retirement(execution, Utc::now()).await? {
        None
    } else {
        deliver(owner, target, execution).await
    };
    delivery.update(owner, target, next)
}

#[derive(Default)]
struct Delivery {
    uploads: Uploads,
    checkout: checkout::Pending,
}

struct Observation {
    execution: Uuid,
    status: serde_json::Value,
    token: DaemonToken,
}

impl Delivery {
    fn update(
        &mut self,
        owner: &mut Coordinator,
        target: &HubTarget,
        next: Option<Observation>,
    ) -> Result<(), crate::source_work::Error> {
        let artifact = if let Some(observed) = next {
            if let Some(transfer) = owner.artifact(observed.execution, &observed.status) {
                Some((transfer, observed.token))
            } else {
                self.checkout.update(owner, target, observed)?;
                None
            }
        } else {
            None
        };
        self.uploads.update(owner, target, artifact);
        Ok(())
    }
}

#[derive(Default)]
struct Uploads {
    active: Option<Uuid>,
    /// Holds a restart of Anima OS until the upload ends (AOS-046).
    restart_lock: Option<RestartLock>,
    task: JoinSet<(Transfer, Answer<Receipt>)>,
}

impl Uploads {
    async fn received(
        &mut self,
        owner: Option<&mut Coordinator>,
        completed: Option<Result<(Transfer, Answer<Receipt>), tokio::task::JoinError>>,
    ) {
        self.active = None;
        self.restart_lock = None;
        if let Some(Ok((transfer, Answer::Accepted(receipt)))) = completed
            && let Some(owner) = owner
            && owner.current().await
        {
            let _ = owner.retain_receipt(&transfer, receipt);
        }
    }

    fn update(
        &mut self,
        owner: &Coordinator,
        target: &HubTarget,
        next: Option<(Transfer, DaemonToken)>,
    ) {
        if self
            .active
            .is_some_and(|execution| !owner.wants_artifact(execution))
        {
            self.task.abort_all();
        }
        if let Some((transfer, token)) = next.filter(|_| self.active.is_none()) {
            let Ok(hub) = owner.hub(&target.hub) else {
                return;
            };
            let short = transfer.execution.simple().to_string();
            let job = format!("artifact upload {}", short.get(..8).unwrap_or(&short));
            // While a restart is being prepared no lock is given: the upload starts after it.
            match RestartLock::hold(&job) {
                Ok(lock) => self.restart_lock = lock,
                Err(error) => {
                    tracing::info!("The artifact upload waits for the device: {error}");
                    return;
                }
            }
            self.active = Some(transfer.execution);
            self.task.spawn(async move {
                let result = hub
                    .upload_artifact(&token, &transfer.request, &transfer.offer)
                    .await;
                (transfer, result)
            });
        }
    }
}

#[cfg(test)]
mod tests;

async fn deliver(
    owner: &mut Coordinator,
    target: &HubTarget,
    execution: Uuid,
) -> Option<Observation> {
    let credential = credential(target).await?;
    let Ok(report) = owner.prepare_report(execution).await else {
        return None;
    };
    let Ok(body) = serde_json::to_value(&report) else {
        return None;
    };
    if !owner.current().await {
        return None;
    }
    let hub = owner.hub(&target.hub).ok()?;
    let answer = hub.report_work(&credential.token, &body).await;
    if !owner.current().await {
        return None;
    }
    match answer {
        Answer::Accepted(response) => {
            if owner.acknowledge(execution, &report, response).is_ok() {
                let status = owner.reconcile(execution).await.ok()?;
                if status["phase"] == "registered"
                    && response.stop.is_none()
                    && owner.current().await
                {
                    let _ = owner.start(execution).await;
                }
                return Some(Observation {
                    execution,
                    status,
                    token: credential.token,
                });
            }
        }
        Answer::Refused(RefusalCode::NotHolder) => {
            let _ = owner.note_lost(execution);
        }
        Answer::Refused(
            RefusalCode::WorkOff | RefusalCode::TokenRefused | RefusalCode::WrongDevice,
        ) => {
            let _ = owner.cancel(execution).await;
        }
        Answer::Refused(_) | Answer::Failed(_) => (),
    }
    None
}

pub(super) async fn credential(target: &HubTarget) -> Option<Credential> {
    target.credential().await
}
