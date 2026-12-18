//! One read of the release host (ROL-006 to ROL-008): the release of this program's own version
//! for each target, checked and kept in the folder, then the folder checked whole and written to
//! `rollout.releases`. The fault of the read is kept for the operator; it names no address.

use std::time::Duration;

use super::{
    super::{
        Error,
        model::Target,
        release::{FETCH_DEADLINE, FetchError, ReleaseHost, Shelf, Wanted, fetch, hub_release, public_key},
        store::{self, Fault, Held, HostRead},
    },
    Rollouts,
};

/// The client of the release host: no redirect, so a release comes only from the origin.
///
/// # Errors
///
/// The TLS backend cannot start.
pub(super) fn client() -> reqwest::Result<reqwest::Client> {
    reqwest::Client::builder()
        .redirect(reqwest::redirect::Policy::none())
        .connect_timeout(Duration::from_secs(10))
        .read_timeout(Duration::from_secs(60))
        .build()
}

const fn fault_of(error: &FetchError) -> Fault {
    match error {
        FetchError::Address => Fault::Address,
        FetchError::Unreachable => Fault::Unreachable,
        FetchError::Status { .. } => Fault::Status,
        FetchError::Refused(_) => Fault::Refused,
        FetchError::Disk(_) => Fault::Disk,
        FetchError::Older => Fault::Older,
        FetchError::Late => Fault::Late,
    }
}

/// Reads the release of this program's version for each target that the folder does not hold.
/// A build with no release version reads nothing (ROL-051).
///
/// # Errors
///
/// The database failed. A fault of the host or of the folder is kept, not returned.
pub(super) async fn read(rollouts: &Rollouts, http: &reqwest::Client) -> Result<(), Error> {
    let Some(version) = hub_release() else {
        return Ok(());
    };
    let now = rollouts.clock.now();
    let folder = rollouts.folder.clone();
    let opened = tokio::task::spawn_blocking(move || Shelf::open(&folder)).await;
    let (Ok(public), Ok(Ok(shelf))) = (public_key(), opened) else {
        let read = HostRead {
            at: now,
            fault: Some(Fault::Disk),
        };
        return Ok(store::write_read(&rollouts.db, read).await?);
    };
    let host = ReleaseHost {
        http,
        origin: &rollouts.origin,
        deadline: FETCH_DEADLINE,
    };
    let mut fault = None;
    for target in [Target::LinuxX8664, Target::DarwinUniversal] {
        let (look, key) = (shelf.clone(), public.clone());
        let kept = tokio::task::spawn_blocking(move || look.release(&key, target, version)).await;
        if matches!(kept, Ok(Some(_))) {
            continue;
        }
        if let Err(error) = fetch(host, Wanted { version, target }, &public, &shelf).await {
            fault = fault.or(Some(fault_of(&error)));
        }
    }
    let held = tokio::task::spawn_blocking(move || shelf.held(&public)).await;
    match held {
        Ok(Ok(held)) => {
            let held: Vec<Held> = held
                .iter()
                .map(|kept| Held {
                    release: kept.release,
                    restore_needed: kept.restore_needed,
                    size: kept.size,
                })
                .collect();
            store::replace(&rollouts.db, &held, now).await?;
        }
        _ => fault = Some(Fault::Disk),
    }
    store::write_read(&rollouts.db, HostRead { at: now, fault }).await?;
    Ok(())
}
