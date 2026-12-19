//! One read of the release host (ROL-006 to ROL-008): the release of this program's own version
//! for each target, and each release that a machine runs or keeps as its previous version (a
//! rollback fetches it, ROL-017), checked and kept in the folder; then the folder checked whole and
//! written to `rollout.releases`. The fault of the read is kept for the operator; it names no
//! address. So is each release of a machine that the host does not have (R-908 item 3).

use std::time::Duration;

use updater_signature::PublicKey;

use super::{
    super::{
        Error,
        model::Target,
        release::{
            FETCH_DEADLINE, FetchError, ReleaseHost, Shelf, Wanted, fetch, hub_release, public_key,
        },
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
        FetchError::Late => Fault::Late,
    }
}

/// Reads each release that the folder does not hold: this program's version for each target,
/// then each version that a machine needs. A build with no release version reads nothing (ROL-051).
///
/// # Errors
///
/// The database failed. A fault of the host or of the folder is kept, not returned; the fault of
/// this program's version comes first.
pub(super) async fn read(rollouts: &Rollouts, http: &reqwest::Client) -> Result<(), Error> {
    let Some(version) = hub_release() else {
        return Ok(());
    };
    let now = rollouts.clock.now();
    let own =
        [Target::LinuxX8664, Target::DarwinUniversal].map(|target| Wanted { version, target });
    let mut needed = own.to_vec();
    needed.extend(store::needed(&rollouts.db).await?);
    let folder = rollouts.folder.clone();
    let opened = tokio::task::spawn_blocking(move || Shelf::open(&folder)).await;
    let (Ok(public), Ok(Ok(shelf))) = (public_key(), opened) else {
        let read = HostRead {
            at: now,
            fault: Some(Fault::Disk),
            missing: Vec::new(),
        };
        return Ok(store::write_read(&rollouts.db, read).await?);
    };
    let host = ReleaseHost {
        http,
        origin: &rollouts.origin,
        deadline: FETCH_DEADLINE,
    };
    let (mut fault, mut absent) = (None, Vec::new());
    for wanted in &needed {
        if let Some(error) = missing(&shelf, public, host, *wanted).await {
            fault = fault.or(Some(fault_of(&error)));
            if not_on_host(&error) && !own.contains(wanted) {
                absent.push(*wanted);
            }
        }
    }
    let held = tokio::task::spawn_blocking(move || {
        shelf.prune(&needed)?;
        shelf.held(&public)
    })
    .await;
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
    let read = HostRead {
        at: now,
        fault,
        missing: absent,
    };
    store::write_read(&rollouts.db, read).await?;
    Ok(())
}

/// The host answered 404 for the record or the file: it does not have the release (R-908 item 3).
const fn not_on_host(error: &FetchError) -> bool {
    matches!(error, FetchError::Status { status: 404, .. })
}

/// Fetches `wanted` unless the folder holds it checked; the fault of the fetch, if any.
async fn missing(
    shelf: &Shelf,
    public: PublicKey,
    host: ReleaseHost<'_>,
    wanted: Wanted,
) -> Option<FetchError> {
    let look = shelf.clone();
    let kept =
        tokio::task::spawn_blocking(move || look.release(&public, wanted.target, wanted.version))
            .await;
    if matches!(kept, Ok(Some(_))) {
        return None;
    }
    fetch(host, wanted, &public, shelf).await.err()
}
