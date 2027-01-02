//! Boot entries of systems from before the start rule. They mount by label, so with two drives
//! they could use an old copy.
use std::{fs, io, path::Path};

use anima_os_maintenance::{cutover, update_window};

use super::refusal::Refusal;
use crate::{Error, Result, records};

/// The start rule (`os/modules/start-drives.nix`) puts this file in each system that has it.
const RULE: &str = "anima-start-drives";

pub const UPDATE: Refusal = Refusal::new(
    "update-open",
    "An update is waiting or is not finished. Let it finish, then make a new plan.",
);

/// An update is staged or on trial. It can still go back to a system without the start rule.
pub fn update_is_open() -> Result<bool> {
    let path = Path::new(update_window::UPDATE_STATE);
    let Some(bytes) = records::protected(path, 64 * 1024)? else {
        return Ok(false);
    };
    let state: serde_json::Value = serde_json::from_slice(&bytes)?;
    Ok(matches!(
        state["phase"].as_str(),
        Some("staged" | "booting")
    ))
}

fn has_rule(system: &str) -> bool {
    Path::new(system).join(RULE).is_file()
}

fn running() -> Result<String> {
    cutover::current_generation()
        .map_err(|_| Error::Refused("The running system cannot be identified."))
}

pub fn running_has_rule() -> Result<bool> {
    Ok(has_rule(&running()?))
}

/// Remove the entries of systems without the rule from a mounted boot partition.
pub fn remove_old(boot: &Path) -> io::Result<()> {
    let running = running().map_err(io::Error::other)?;
    remove(&boot.join("loader/entries"), &running, has_rule)
}

fn remove(entries: &Path, running: &str, has_rule: impl Fn(&str) -> bool) -> io::Result<()> {
    let mut old = Vec::new();
    // Every entry is read before the first one goes.
    for entry in fs::read_dir(entries)? {
        let path = entry?.path();
        if path.extension().is_none_or(|kind| kind != "conf") {
            continue;
        }
        let text = fs::read_to_string(&path)?;
        if system(&text).is_some_and(|system| system != running && !has_rule(system)) {
            old.push(path);
        }
    }
    for path in old {
        fs::remove_file(path)?;
    }
    Ok(())
}

/// The system that an entry starts.
fn system(entry: &str) -> Option<&str> {
    entry
        .lines()
        .filter_map(|line| line.trim().strip_prefix("options"))
        .flat_map(str::split_whitespace)
        .find_map(|word| word.strip_prefix("init=")?.strip_suffix("/init"))
        .filter(|system| system.starts_with("/nix/store/"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_entries_of_other_systems_without_the_rule_go() {
        let folder = std::env::temp_dir().join(format!("anima-entries-{}", std::process::id()));
        fs::create_dir_all(&folder).expect("a folder");
        let entry = |name: &str, options: &str| {
            fs::write(folder.join(name), format!("title A\noptions {options}\n"))
                .expect("an entry");
        };
        entry("running.conf", "init=/nix/store/running/init quiet");
        entry("new.conf", "quiet init=/nix/store/new/init");
        entry("old.conf", "init=/nix/store/old/init");
        entry("other.conf", "root=/dev/sda1");
        entry("old.txt", "init=/nix/store/old/init");
        // The running system stays also when it has no rule.
        remove(&folder, "/nix/store/running", |system| {
            system == "/nix/store/new"
        })
        .expect("a clean-up");
        let mut left: Vec<_> = fs::read_dir(&folder)
            .expect("a folder")
            .map(|entry| {
                entry
                    .expect("an entry")
                    .file_name()
                    .into_string()
                    .expect("a name")
            })
            .collect();
        left.sort();
        assert_eq!(left, ["new.conf", "old.txt", "other.conf", "running.conf"]);
        fs::remove_dir_all(&folder).expect("an empty folder");
    }
}
