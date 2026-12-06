//! The network rule of the jobs (PRO-064, R-NEW-jobspublic): the unit denies the local ranges, and
//! before each job the program asks for the current addresses of the computer, of its router and of
//! the hub too, and proves that the rule denies each of them before it says that it is ready.

use std::{net::IpAddr, path::Path, time::Duration};

pub mod addresses;
pub mod deny;
pub mod probe;
pub mod stun;

/// The longest wait for the root step of the rule after a request.
const RULE_WAIT: Duration = Duration::from_secs(15);

/// The wait between two probes while the rule changes.
const PROBE_EVERY: Duration = Duration::from_millis(500);

/// Whether the rule denies each range, each address of the computer, the public address of its
/// router as each STUN server sees it, and each address of the hub. When it does not, the program
/// writes the request at `request`, which the root step reads, and probes again until
/// [`RULE_WAIT`]. When no STUN server answers, the public address of the router is not known, and
/// the rule does not hold.
pub async fn holds(request: &Path, hub: &[IpAddr]) -> bool {
    let router = stun::router().await;
    if router.is_empty() {
        return false;
    }
    let mut asked: Vec<IpAddr> = hub.iter().copied().chain(router).collect();
    asked.extend(addresses::of_computer());
    if probe::holds(&asked) {
        return true;
    }
    if deny::ask(request, &asked).is_err() {
        return false;
    }
    let until = tokio::time::Instant::now() + RULE_WAIT;
    while tokio::time::Instant::now() < until {
        tokio::time::sleep(PROBE_EVERY).await;
        if probe::holds(&asked) {
            return true;
        }
    }
    false
}
