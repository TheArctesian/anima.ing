mod automatic;
mod halt;
mod instruction;
mod ledger;
mod membership;
mod progress;
mod release;
mod review;
mod said;
mod serving;
mod state;
mod steps;
mod store;
mod update_check;

use chrono::{DateTime, TimeZone as _, Utc};

use super::{Cause, Machine, Outcome, Reach, Release, Said, Target, Try};
use crate::{fleet::builds::Version, ids::DeviceId};

const OLD: &str = "0.2.3";
const NEW: &str = "0.3.0";

fn at(seconds: i64) -> DateTime<Utc> {
    Utc.timestamp_opt(1_800_000_000 + seconds, 0).unwrap()
}

fn version(text: &str) -> Version {
    text.parse().unwrap()
}

fn device(number: u8) -> DeviceId {
    format!("0190a000-0000-7000-8001-0000000000{number:02}")
        .parse()
        .unwrap()
}

fn machine(number: u8) -> Machine {
    Machine {
        device: device(number),
        installed: Some(version(OLD)),
        reach: Reach::Connected,
        with_hub: false,
        held: false,
        said: Some(Said {
            target: Some(Target::LinuxX8664),
            switch_on: true,
            previous: None,
            busy: false,
            last: None,
        }),
    }
}

fn with_said(mut machine: Machine, change: impl FnOnce(&mut Said)) -> Machine {
    change(machine.said.as_mut().unwrap());
    machine
}

fn tried(machine: Machine, text: &str, outcome: Outcome, tries: u8) -> Machine {
    with_said(machine, |said| {
        said.last = Some(Try {
            version: version(text),
            outcome,
            tries,
        });
    })
}

fn updated(mut machine: Machine, text: &str) -> Machine {
    machine.installed = Some(version(text));
    tried(machine, text, Outcome::Installed, 1)
}

fn rolled_back(machine: Machine, text: &str, tries: u8) -> Machine {
    tried(machine, text, Outcome::RolledBack(Cause::NoCheck), tries)
}

fn release(text: &str, from: &str) -> Release {
    Release {
        version: version(text),
        target: Target::LinuxX8664,
        replaces_from: version(from),
    }
}
