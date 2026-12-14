//! The answer to `public_ports` (K10 Section 6.4.2, "Public ports"): the entries of the file
//! that count now. An entry counts only for an application that the hub installed here, on a
//! port that its final form publishes now, and never for a port of
//! [`NEVER_PUBLIC`](crate::settings::NEVER_PUBLIC) or an application that holds the socket of
//! the engine. Each entry left out is logged with its reason, never with more.

use std::path::Path;

use anima_applications_wire::{MAX_PUBLIC_PORTS, PublicPort};
use serde_json::Value;

use crate::{
    Paths,
    execution::files::Store,
    settings::{NotPublic, may_be_public},
};

/// The largest final form that is read.
const LARGEST_FINAL_FORM: u64 = 1 << 20;

pub(super) fn reported(paths: &Paths, entries: &[PublicPort]) -> Vec<PublicPort> {
    let Ok(store) = Store::open(Path::new(&paths.root)) else {
        return Vec::new();
    };
    entries
        .iter()
        .filter(|entry| match counts(&store, paths, entry) {
            Ok(()) => true,
            Err(reason) => {
                eprintln!(
                    "public_ports application={} port={} left_out={reason:?}",
                    entry.application, entry.port
                );
                false
            }
        })
        .take(MAX_PUBLIC_PORTS)
        .cloned()
        .collect()
}

fn counts(store: &Store<'_>, paths: &Paths, entry: &PublicPort) -> Result<(), NotPublic> {
    if !may_be_public(entry.port) {
        return Err(NotPublic::PortNeverPublic);
    }
    let path = paths.application(&entry.application).final_form();
    if !store.has_private_file(&path).unwrap_or(false) {
        return Err(NotPublic::NotInstalled);
    }
    let form: Value = store
        .read_small_file(&path, LARGEST_FINAL_FORM)
        .ok()
        .and_then(|bytes| serde_json::from_slice(&bytes).ok())
        .ok_or(NotPublic::NotInstalled)?;
    check(&form, entry.port, &paths.socket)
}

/// Pure: the rule for one final form.
pub(crate) fn check(form: &Value, port: u16, engine: &str) -> Result<(), NotPublic> {
    let services = form
        .get("services")
        .and_then(Value::as_object)
        .ok_or(NotPublic::NotInstalled)?;
    let holds_engine = services.values().any(|service| {
        service
            .get("volumes")
            .and_then(Value::as_array)
            .is_some_and(|mounts| mounts.iter().any(|mount| is_engine(mount, engine)))
    });
    if holds_engine {
        return Err(NotPublic::HoldsEngine);
    }
    let published = services.values().any(|service| {
        service
            .get("ports")
            .and_then(Value::as_array)
            .is_some_and(|ports| {
                ports.iter().any(|entry| {
                    entry.get("published").and_then(Value::as_u64) == Some(u64::from(port))
                })
            })
    });
    if published {
        Ok(())
    } else {
        Err(NotPublic::NotPublished)
    }
}

/// A mount holds the engine when its source is the engine socket, a folder above it, or any
/// socket file. A mount not in the long form (an object) is read as holding it (fail closed).
fn is_engine(mount: &Value, engine: &str) -> bool {
    if !mount.is_object() {
        return true;
    }
    let Some(source) = mount.get("source").and_then(Value::as_str) else {
        return false;
    };
    let source = source.trim_end_matches('/');
    let above = source.is_empty() || engine.starts_with(&format!("{source}/"));
    source == engine
        || above
        || std::path::Path::new(source)
            .extension()
            .is_some_and(|e| e.eq_ignore_ascii_case("sock"))
}
