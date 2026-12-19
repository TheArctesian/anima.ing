//! `anima-hub update fetch <target> <folder> [<version>]`: reads one daemon release from the release
//! host, checks it with the public key in this program, and keeps it in the folder (ROL-006 to
//! ROL-008). Without a version it reads the release of this hub (ROL-051). It needs no secret and
//! no other setting of the hub; it prints the target, the version and the size, never bytes of the
//! release. It removes no release: only the hub knows which versions its machines run or keep
//! (ROL-017), so the hub removes them, and writes `rollout.releases`, at its next read of the
//! release host (U11 review, F5).

use std::{collections::BTreeMap, path::Path};

use anima_hub::{
    config,
    fleet::rollout::{
        release::{FETCH_DEADLINE, ReleaseHost, Shelf, Wanted, fetch, hub_release, public_key},
        target_named,
    },
};

use crate::{StartError, upkeep};

/// Runs `anima-hub update <args>`; returns the line to print.
pub(super) async fn run(
    env: &BTreeMap<String, String>,
    args: &[&str],
) -> Result<String, StartError> {
    let (target, folder, version) = match args {
        ["fetch", target, folder] => (*target, *folder, None),
        ["fetch", target, folder, version] => (*target, *folder, Some(*version)),
        _ => return Err(StartError::Usage),
    };
    let named = target;
    let target = target_named(named).ok_or(StartError::Usage)?;
    let version = match version {
        Some(text) => text.parse().map_err(|_| StartError::Usage)?,
        None => hub_release().ok_or(StartError::NoReleaseVersion)?,
    };
    let origin = config::release_host_from_env(env)?;
    let http = upkeep::publishing_client().map_err(|_| StartError::Http)?;
    let public = public_key().map_err(|_| StartError::PublicKey)?;
    let shelf = Shelf::open(Path::new(folder)).map_err(|error| StartError::Folder(error.kind()))?;
    let host = ReleaseHost {
        http: &http,
        origin: &origin,
        deadline: FETCH_DEADLINE,
    };
    let wanted = Wanted { version, target };
    let kept = fetch(host, wanted, &public, &shelf).await?;
    Ok(format!(
        "Kept: anima-daemon {} for {named} of {} bytes, checked with the public key of this program.",
        kept.release.version, kept.size
    ))
}
