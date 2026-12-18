//! D18-ATLAS-RESOLVE. Only system-owned placement records and provider-specific facts.
mod metadata;
mod regions;
#[cfg(test)]
mod tests;

use daemon_core::wire::{LocationFix, LocationSource};
use std::fs::{self, Metadata};
use std::io::Read as _;
use std::os::unix::fs::MetadataExt as _;
use std::path::Path;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Provider {
    Hetzner,
    Aws,
    Google,
    Azure,
    DigitalOcean,
    Vultr,
}

impl Provider {
    fn named(name: &str) -> Option<Self> {
        match name.to_ascii_lowercase().as_str() {
            "hetzner" | "hcloud" => Some(Self::Hetzner),
            "aws" | "ec2" => Some(Self::Aws),
            "gce" | "gcp" | "google" => Some(Self::Google),
            "azure" => Some(Self::Azure),
            "digitalocean" => Some(Self::DigitalOcean),
            "vultr" => Some(Self::Vultr),
            _ => None,
        }
    }
}

pub(super) async fn discover() -> Option<LocationFix> {
    let (latitude, longitude) = match local() {
        Some(point) => point,
        None => metadata::discover().await?,
    };
    Some(LocationFix {
        latitude,
        longitude,
        accuracy: 200_000.,
        source: LocationSource::Cloud,
    })
}

fn local() -> Option<(f64, f64)> {
    // The pool writes only its physical placement, never host instance data.
    if let Some(record) = trusted("/run/anima-placement/region", 128) {
        return hosted(&record);
    }
    cloud_init(&trusted("/run/cloud-init/instance-data.json", 256 * 1024)?)
}

fn hosted(record: &str) -> Option<(f64, f64)> {
    let (provider, region) = record.trim().split_once(':')?;
    Provider::named(provider)?.region(region)
}

fn cloud_init(record: &str) -> Option<(f64, f64)> {
    let document: serde_json::Value = serde_json::from_str(record).ok()?;
    let v1 = &document["v1"];
    let provider = Provider::named(
        v1["cloud_name"]
            .as_str()
            .or_else(|| v1["platform"].as_str())?,
    )?;
    let zone = v1["availability_zone"]
        .as_str()
        .and_then(|name| provider.region(name));
    let region = v1["region"].as_str().and_then(|name| provider.region(name));
    match (zone, region) {
        (Some(a), Some(b)) if a != b => None,
        _ => zone.or(region),
    }
}

fn protected(stat: &Metadata) -> bool {
    stat.uid() == 0 && stat.mode() & 0o022 == 0
}

fn trusted(name: &str, limit: u64) -> Option<String> {
    let path = Path::new(name);
    for directory in path.ancestors().skip(1) {
        let stat = directory.symlink_metadata().ok()?;
        if !stat.is_dir() || !protected(&stat) {
            return None;
        }
    }
    let stat = path.symlink_metadata().ok()?;
    if !stat.is_file() || !protected(&stat) || stat.len() > limit {
        return None;
    }
    let file = fs::File::open(path).ok()?;
    let opened = file.metadata().ok()?;
    if !protected(&opened) || opened.ino() != stat.ino() || opened.dev() != stat.dev() {
        return None;
    }
    bounded(file, limit)
}

fn bounded(input: impl std::io::Read, limit: u64) -> Option<String> {
    let mut text = String::new();
    let size = input.take(limit + 1).read_to_string(&mut text).ok()?;
    (size as u64 <= limit).then_some(text)
}
