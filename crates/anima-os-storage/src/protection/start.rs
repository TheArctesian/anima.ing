//! What the start rule (`os/modules/start-drives.nix`) chose, from `/run/anima-drives/state`.
use std::path::Path;

use anima_os_disks::disks::Disk;
use anima_os_maintenance::durable;

use crate::{Result, records};

const STATE: &str = "/run/anima-drives/state";

/// The start leaves this file when the loader did not say from which drive it came.
const NO_LOADER: &str = "/run/anima-drives/no-loader";

/// With two drives, a start without that word stops. What cannot be read counts as no word.
pub fn no_loader_word() -> bool {
    Path::new(NO_LOADER).try_exists().unwrap_or(true)
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum Start {
    /// This system has no start rule, or the rule left nothing that can be read.
    #[default]
    Unknown,
    Single,
    Both,
    /// Started on the drive with this serial number, without the other one.
    Alone(String),
    /// Started in the middle of a job.
    Joining,
    Stopped,
}

pub fn read() -> Start {
    records::protected(Path::new(STATE), 4096)
        .ok()
        .flatten()
        .and_then(|bytes| String::from_utf8(bytes).ok())
        .map_or(Start::Unknown, |text| parse(&text))
}

/// The two copies are equal again, so the drive that was alone is not alone any more.
pub fn now_both() -> Result<()> {
    Ok(durable::replace(Path::new(STATE), b"both\n", 0o644)?)
}

fn parse(text: &str) -> Start {
    let words: Vec<_> = text.split_whitespace().collect();
    match words.as_slice() {
        ["single", _] => Start::Single,
        ["both"] => Start::Both,
        ["alone", serial, "missing" | "old-copy"] => Start::Alone((*serial).to_owned()),
        ["joining", _, _] => Start::Joining,
        ["stopped", ..] => Start::Stopped,
        _ => Start::Unknown,
    }
}

/// The name that the start rule gives a drive: its serial number as one word, or its device name.
pub fn names(serial: &str, disk: &Disk) -> bool {
    let own = disk.serial.as_deref().unwrap_or_default();
    let own = own.split_whitespace().collect::<Vec<_>>().join("_");
    if own.is_empty() {
        disk.path.strip_prefix("/dev/") == Some(serial)
    } else {
        own == serial
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn every_state_of_the_start_rule_is_known_and_nothing_else() {
        for (text, start) in [
            ("single A\n", Start::Single),
            ("both\n", Start::Both),
            ("alone A missing\n", Start::Alone("A".into())),
            ("alone A old-copy\n", Start::Alone("A".into())),
            ("joining A B\n", Start::Joining),
            ("stopped split\n", Start::Stopped),
            ("", Start::Unknown),
            ("alone A\n", Start::Unknown),
            ("both A\n", Start::Unknown),
        ] {
            assert_eq!(parse(text), start, "{text}");
        }
    }

    #[test]
    fn a_serial_with_spaces_is_one_word_in_the_state() {
        let disk = |serial| {
            serde_json::from_value::<Disk>(json!({"path":"/dev/sda","type":"disk","serial":serial}))
                .expect("a disk")
        };
        assert!(names("WD_1_2", &disk(Some(" WD 1  2 "))));
        assert!(!names("sda", &disk(Some("WD"))));
        assert!(names("sda", &disk(None)));
    }
}
