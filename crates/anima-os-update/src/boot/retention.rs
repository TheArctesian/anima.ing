//! Remove the kernels on the ESP and the system generations that no boot entry and no
//! retained system needs, so that later updates keep their free space (OS3-R15).
#[cfg(test)]
mod tests;

use crate::{Error, Result, command, state};
use std::{collections::BTreeSet, fs, io, path::Path, time::Duration};

use super::ENTRIES;

pub const ASSETS: &str = "/boot/EFI/anima";
const PROFILES: &str = "/nix/var/nix/profiles";
/// A collection that runs longer stops; the next run continues it.
const COLLECTION_LIMIT: Duration = Duration::from_mins(30);

/// The store hash that names the kernel folder of a system on the ESP.
pub fn asset_name(system: &str) -> Option<&str> {
    let name = Path::new(system).file_name()?.to_str()?;
    let (hash, _) = name.split_once('-')?;
    store_hash(hash).then_some(hash)
}

fn store_hash(name: &str) -> bool {
    name.len() == 32
        && name
            .bytes()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit())
}

/// The asset folders and the system that one boot entry names.
fn named(entry: &str) -> (Vec<&str>, Option<&str>) {
    let mut folders = Vec::new();
    let mut system = None;
    for line in entry.lines() {
        let mut words = line.split_whitespace();
        match words.next() {
            Some("linux" | "initrd") => {
                let folder = words
                    .next()
                    .and_then(|path| path.strip_prefix("/EFI/anima/"))
                    .and_then(|rest| rest.split_once('/'))
                    .map(|(folder, _)| folder);
                folders.extend(folder);
            }
            Some("options") => {
                system = words
                    .filter_map(|word| word.strip_prefix("init="))
                    .find_map(|init| init.strip_suffix("/init"))
                    .or(system);
            }
            _ => {}
        }
    }
    (folders, system)
}

/// Asset folders that no entry names and that hold no kernel of a kept system.
pub fn stale_assets<'a>(folders: &'a [String], entries: &[String], keep: &[&str]) -> Vec<&'a str> {
    let needed: BTreeSet<&str> = entries
        .iter()
        .flat_map(|entry| named(entry).0)
        .chain(keep.iter().filter_map(|system| asset_name(system)))
        .collect();
    folders
        .iter()
        .map(String::as_str)
        .filter(|folder| store_hash(folder) && !needed.contains(folder))
        .collect()
}

/// Generations other than the selected one whose system no entry boots and no one keeps.
pub fn stale_generations<'a>(
    generations: &'a [(String, String)],
    selected: &str,
    entries: &[String],
    keep: &[&str],
) -> Vec<&'a str> {
    let needed: BTreeSet<&str> = entries
        .iter()
        .filter_map(|entry| named(entry).1)
        .chain(keep.iter().copied())
        .collect();
    generations
        .iter()
        .filter(|(name, target)| {
            generation_number(name).is_some()
                && name != selected
                && !needed.contains(target.as_str())
        })
        .map(|(name, _)| name.as_str())
        .collect()
}

fn generation_number(name: &str) -> Option<u64> {
    name.strip_prefix("system-")?
        .strip_suffix("-link")?
        .parse()
        .ok()
}

/// Remove stale ESP folders and generations. Reads every entry first; an unreadable entry stops it.
pub fn prune(keep: &[&str]) -> Result<usize> {
    let entries = boot_entries()?;
    let folders = names(Path::new(ASSETS))?;
    let mut removed = 0;
    for folder in stale_assets(&folders, &entries, keep) {
        let path = Path::new(ASSETS).join(folder);
        if fs::symlink_metadata(&path)?.is_dir() {
            fs::remove_dir_all(path)?;
            removed += 1;
        }
    }
    let profiles = Path::new(PROFILES);
    let selected = match fs::read_link(profiles.join("system")) {
        Ok(selected) => selected,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(removed),
        Err(error) => return Err(error.into()),
    };
    let selected = selected
        .to_str()
        .ok_or(Error::Refused("The selected system generation is invalid."))?;
    let mut generations = Vec::new();
    for name in names(profiles)? {
        if generation_number(&name).is_some()
            && let Some(target) = fs::read_link(profiles.join(&name))?.to_str()
        {
            generations.push((name.clone(), target.to_owned()));
        }
    }
    // The other drive of a mirrored system can still start the system of its last copy (OS3-R42).
    let copied = super::copy::record::copied();
    let keep: Vec<&str> = keep.iter().copied().chain(copied.as_deref()).collect();
    for name in stale_generations(&generations, selected, &entries, &keep) {
        fs::remove_file(profiles.join(name))?;
        removed += 1;
    }
    Ok(removed)
}

/// Delete store paths that no root holds; the kept systems are roots through their pins.
pub async fn collect() -> Result<()> {
    command::run_within("nix-store", &["--gc"], COLLECTION_LIMIT)
        .await
        .map(drop)
}

fn boot_entries() -> Result<Vec<String>> {
    let mut entries = Vec::new();
    for name in names(Path::new(ENTRIES))? {
        if Path::new(&name)
            .extension()
            .is_some_and(|ext| ext == "conf")
        {
            let bytes = state::read_bounded(&Path::new(ENTRIES).join(name), 65536)?;
            entries.push(
                String::from_utf8(bytes)
                    .map_err(|_| Error::Refused("A boot entry is not readable text."))?,
            );
        }
    }
    Ok(entries)
}

fn names(folder: &Path) -> Result<Vec<String>> {
    let listing = match fs::read_dir(folder) {
        Ok(listing) => listing,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(error.into()),
    };
    let mut names = Vec::new();
    for listed in listing {
        if let Ok(name) = listed?.file_name().into_string() {
            names.push(name);
        }
    }
    Ok(names)
}
