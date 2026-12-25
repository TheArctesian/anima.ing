//! The claims for container work of a computer that is not Anima OS (K10 Section 4; task H62).
#[cfg(test)]
mod tests;

use std::{path::Path, sync::Arc, time::Duration};

use daemon_core::wire::{DaemonToken, Switch};
use tokio::time::{MissedTickBehavior, interval};

use super::{
    Hosting, HubTarget,
    claim::{self, Offered},
};
use crate::{
    applications::Owner, config::home::Home, hub::answer::Answer, work_machine, work_switch,
};

/// How often the daemon asks for work while the program offers it (K10 Section 4).
const CLAIM_EVERY: Duration = Duration::from_secs(10);

/// Asks for nothing until the applications program is installed. On Anima OS the source owner
/// sends the claim.
pub(in crate::runtime) async fn run(home: Home, target: HubTarget) {
    if std::env::var("ANIMA_MANAGED_CODE").as_deref() == Ok("1") {
        return;
    }
    let Some(owner) = Owner::of_this_computer() else {
        return;
    };
    let mut hosting = None;
    let mut ticks = interval(CLAIM_EVERY);
    ticks.set_missed_tick_behavior(MissedTickBehavior::Delay);
    loop {
        ticks.tick().await;
        if hosting.is_none() && owner.is_installed() {
            hosting = Hosting::open(&home, &target).await;
        }
        if let Some(hosting) = hosting.as_mut()
            && let Some(credential) = target.credential().await
        {
            let token = Arc::new(credential.token);
            poll(home.dir(), (&target, token), hosting).await;
        }
    }
}

async fn poll(dir: &Path, (target, token): (&HubTarget, Arc<DaemonToken>), hosting: &mut Hosting) {
    if !hosting.current().await {
        return;
    }
    let Some(mut claim) = claim::empty(target.device) else {
        return;
    };
    claim.holds = hosting.holds();
    hosting.tick(target, &token);
    // The switch and the state of the jobs are of the machine; with no free slot no job comes here.
    if work_switch::is_on(dir).unwrap_or(false) {
        claim.switch = Switch::On;
    }
    claim.unclean = work_machine::is_unclean(dir);
    let mut offered = Offered::by(Some(hosting)).await;
    offered.add_to(&mut claim, Some(hosting)).await;
    let answer = offered
        .submit((&target.hub, &token), &mut claim, Some(hosting))
        .await;
    if let Answer::Accepted(Some(item)) = answer
        && offered.covers(&item)
    {
        hosting.submit(target, token, item);
    }
}
