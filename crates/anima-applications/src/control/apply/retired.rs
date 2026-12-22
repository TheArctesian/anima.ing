//! Remove the images that an application pulled and no version of any application holds (OS3-R16).
//!
//! Only a reference in the `pulled.json` of the applied application can go. It stays when its
//! digest is in the current or the kept version, or when a different application also pulled it,
//! so that a rollback (`--pull never`) never loses its image. `docker image rm` runs without
//! `--force`: the engine refuses to remove an image that a container uses, running or not.
use std::{
    collections::BTreeSet,
    fs,
    time::{Duration, Instant},
};

use crate::{
    Installed, Paths,
    execution::{Fault, check_socket, files::Store, process},
    forms::is_uuid,
    inventory::digest_of,
    json::{self, Json},
    work::apply::MAX_PULLED_BYTES,
};

use super::records;

/// The longest time that the removal can add to an apply.
const LONGEST: Duration = Duration::from_secs(20);

/// Remove the retired images of `application` and write its `pulled.json` without them.
///
/// # Errors
/// A fault of the store or of Docker; the images that are not removed stay in `pulled.json`.
pub(super) fn remove(
    store: &Store<'_>,
    paths: &Paths,
    application: &str,
    deadline: Instant,
) -> Result<usize, Fault> {
    let records = records::read(store, paths, application)?;
    let Some(installed) = records.installed(application) else {
        return Ok(0);
    };
    let elsewhere = pulled_elsewhere(store, paths, application)?;
    let deadline = deadline.min(Instant::now() + LONGEST);
    let mut removed = BTreeSet::new();
    for reference in retired(installed, &elsewhere) {
        if Instant::now() >= deadline {
            break;
        }
        if gone(paths, reference, deadline)? {
            removed.insert(reference.to_owned());
        }
    }
    if removed.is_empty() {
        return Ok(0);
    }
    let folders = paths.application(application);
    store.write(&folders.pulled(), &still_pulled(installed, &removed))?;
    store.sync_record(&folders.pulled())?;
    Ok(removed.len())
}

/// The references of `installed` that no version holds and no different application pulled.
fn retired<'a>(installed: &'a Installed, elsewhere: &BTreeSet<String>) -> Vec<&'a str> {
    let held: BTreeSet<&str> = installed
        .current
        .iter()
        .chain(installed.kept.iter().flatten())
        .map(|one| one.digest.as_str())
        .collect();
    installed
        .pulled
        .iter()
        .filter(|reference| digest_of(reference).is_some_and(|digest| !held.contains(digest)))
        .filter(|reference| !elsewhere.contains(*reference))
        .map(String::as_str)
        .collect()
}

/// The record `pulled.json` without the removed references.
fn still_pulled(installed: &Installed, removed: &BTreeSet<String>) -> Vec<u8> {
    let kept = installed
        .pulled
        .iter()
        .filter(|reference| !removed.contains(*reference))
        .map(|reference| Json::text(reference))
        .collect();
    json::written(&Json::List(kept)).into_bytes()
}

/// Each reference that a different application pulled. A record that cannot be read stops the
/// removal, so that an image is never removed on a guess.
fn pulled_elsewhere(
    store: &Store<'_>,
    paths: &Paths,
    application: &str,
) -> Result<BTreeSet<String>, Fault> {
    let mut elsewhere = BTreeSet::new();
    for entry in fs::read_dir(&paths.root)? {
        let name = entry?.file_name();
        let Some(other) = name.to_str().filter(|name| is_uuid(name)) else {
            continue;
        };
        if other == application {
            continue;
        }
        let path = paths.application(other).pulled();
        if !store.has_private_file(&path)? {
            continue;
        }
        let bytes = store.read_small_file(&path, MAX_PULLED_BYTES)?;
        let pulled: Vec<String> = serde_json::from_slice(&bytes)
            .map_err(|_| Fault::Storage(std::io::ErrorKind::InvalidData))?;
        elsewhere.extend(pulled);
    }
    Ok(elsewhere)
}

/// True when the engine no longer has `reference`: removed now, or before.
fn gone(paths: &Paths, reference: &str, deadline: Instant) -> Result<bool, Fault> {
    check_socket(paths)?;
    let remove = paths.docker(&["image", "rm"], &[reference]);
    match process::capture(paths, &remove, deadline) {
        Ok(_) => return Ok(true),
        Err(Fault::CommandFailed) => {}
        Err(fault) => return Err(fault),
    }
    check_socket(paths)?;
    let inspect = paths.docker(&["image", "inspect", "--format", "{{.Id}}"], &[reference]);
    match process::capture(paths, &inspect, deadline) {
        Ok(_) => Ok(false),
        Err(Fault::CommandFailed) => Ok(true),
        Err(fault) => Err(fault),
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::{retired, still_pulled};
    use crate::{Installed, Pulled};

    const APPLICATION: &str = "0b7e2f0e-4a51-4f43-9a1b-6d3f0a0c9e21";

    fn digest(one: char) -> String {
        format!("sha256:{}", one.to_string().repeat(64))
    }

    fn reference(name: &str, one: char) -> String {
        format!("{name}@{}", digest(one))
    }

    fn version(one: char) -> Vec<Pulled> {
        vec![Pulled {
            service: "web".to_owned(),
            image: format!("example/web@{}", digest(one)),
            digest: digest(one),
        }]
    }

    fn installed(pulled: &[String]) -> Installed {
        Installed {
            application: APPLICATION.to_owned(),
            has_files: true,
            current: version('c'),
            kept: Some(version('b')),
            pulled: pulled.to_vec(),
            subnets: Vec::new(),
        }
    }

    #[test]
    fn os3_r16_only_an_image_that_no_version_holds_and_no_other_application_pulled_goes() {
        let old = reference("example/web", 'a');
        let shared = reference("example/cache", 'd');
        let pulled = [
            old.clone(),
            reference("example/web", 'b'),
            reference("example/web", 'c'),
            reference("mirror/web", 'c'),
            shared.clone(),
        ];
        let elsewhere = BTreeSet::from([shared]);

        assert_eq!(retired(&installed(&pulled), &elsewhere), [old.as_str()]);
    }

    #[test]
    fn os3_r16_the_record_keeps_each_image_that_stayed() {
        let old = reference("example/web", 'a');
        let current = reference("example/web", 'c');
        let installed = installed(&[old.clone(), current.clone()]);

        let written = still_pulled(&installed, &BTreeSet::from([old]));
        let record: Vec<String> = serde_json::from_slice(&written).expect("a list");

        assert_eq!(record, [current]);
    }
}
