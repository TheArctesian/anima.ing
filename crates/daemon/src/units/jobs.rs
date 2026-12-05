//! The admin step of the jobs program (task W4 of the projects and builds plan; PRO-065):
//! `anima-daemon jobs on` makes the system user of the jobs with a range of subordinate IDs of its
//! own, and puts the program, its settings and its system unit in place; `anima-daemon jobs off`
//! takes the program and the unit out. Fixed commands only, as the model launcher (R-327); no
//! argument comes from outside this program but the paths that it made, the user ID and the range
//! that the files of the system give.

use std::{net::IpAddr, path::Path};

use daemon_core::work::{container::MachineLimits, socket::USER};

use super::launcher::{Elevation, step};
use super::step::Step;

pub mod offer;
#[cfg(test)]
mod tests;

pub const QUESTION_ON: &str = "Set jobs on with sudo? [y/N] ";
pub const QUESTION_OFF: &str = "Set jobs off with sudo? [y/N] ";

/// The program file of the jobs program beside the daemon program.
pub const PROGRAM_NAME: &str = "anima-jobs";

pub const UNIT: &str = "anima-jobs.service";

/// The file of [`UNIT`]: the sign that jobs are on.
pub const UNIT_FILE: &str = "/etc/systemd/system/anima-jobs.service";

pub const UNIT_TEXT: &str = include_str!("../../units/anima-jobs.system.unit");

/// Public resolvers for the jobs program, so that it never asks a loopback service (PRO-064).
pub const RESOLVERS_TEXT: &str = "nameserver 1.1.1.1\nnameserver 9.9.9.9\n";

/// The image of each job: the runner image of GitHub, version 2.338.2, by its digest only, so
/// that the runtime finds it by the digest. A later version of the daemon names a later one.
pub const IMAGE: &str = "ghcr.io/actions/actions-runner@sha256:6d0b2d80d80f143f77dcb676e50920100bbb547e39e883454d57f45ab8c31300";

/// The count of subordinate IDs of the user of the jobs.
pub const RANGE: u64 = 65536;

/// The lowest subordinate ID that the step gives, above each ID of a person.
const FIRST: u64 = 100_000;

pub const PODMAN: &str = "/usr/bin/podman";
const HOME: &str = "/var/lib/anima-jobs";
const DROP_IN: &str = "/etc/systemd/system/anima-jobs.service.d/hub.conf";
const PROGRAM: &str = "/usr/local/libexec/anima/anima-jobs";
const SETTINGS: &str = "/etc/anima/jobs.json";
const RESOLVERS: &str = "/etc/anima/jobs-resolv.conf";
const INSTALL: &str = "/usr/bin/install";
const REMOVE: &str = "/usr/bin/rm";
const SYSTEMCTL: &str = "/usr/bin/systemctl";
const USERADD: &str = "/usr/sbin/useradd";
const USERMOD: &str = "/usr/sbin/usermod";
const NOLOGIN: &str = "/usr/sbin/nologin";

/// The user id of `name` in the text of `/etc/passwd`. A system user is always in that file.
#[must_use]
pub fn uid_in(passwd: &str, name: &str) -> Option<u32> {
    passwd.lines().find_map(|line| {
        let mut fields = line.split(':');
        (fields.next()? == name).then(|| fields.nth(1)?.parse().ok())?
    })
}

fn ranges(text: &str) -> impl Iterator<Item = (&str, u64, u64)> {
    text.lines().filter_map(|line| {
        let mut fields = line.trim().split(':');
        let name = fields.next()?;
        let start: u64 = fields.next()?.parse().ok()?;
        let count: u64 = fields.next()?.parse().ok()?;
        Some((name, start, start.checked_add(count)?))
    })
}

/// Whether `user` has a range in the text of `/etc/subuid` or `/etc/subgid`.
#[must_use]
pub fn has_range(text: &str, user: &str) -> bool {
    ranges(text).any(|(name, _, _)| name == user)
}

/// The start of a range of [`RANGE`] IDs above each range of `/etc/subuid` and `/etc/subgid`, so
/// that it overlaps no other (PRO-065). `None` past the IDs of the system.
#[must_use]
pub fn free_range(users: &str, groups: &str) -> Option<u64> {
    let end = ranges(users)
        .chain(ranges(groups))
        .map(|(_, _, end)| end)
        .fold(FIRST, u64::max);
    let start = end.div_ceil(RANGE) * RANGE;
    u32::try_from(start + RANGE).is_ok().then_some(start)
}

/// The settings of the jobs program: the user of the daemon that it takes, the image and the
/// runtime.
#[must_use]
pub fn settings_text(daemon_uid: u32) -> String {
    let settings = serde_json::json!({
        "daemonUid": daemon_uid,
        "image": IMAGE,
        "podman": PODMAN,
        "limits": MachineLimits::default(),
    });
    format!("{settings}\n")
}

/// The drop-in that denies each address of the hub to the jobs (PRO-064).
#[must_use]
pub fn drop_in_text(hub: &[IpAddr]) -> String {
    let addresses: Vec<String> = hub.iter().map(ToString::to_string).collect();
    if addresses.is_empty() {
        return "[Service]\n".to_owned();
    }
    format!("[Service]\nIPAddressDeny={}\n", addresses.join(" "))
}

/// The files that `on` copies from: the program beside the daemon program, and private temporary
/// files with the texts of this module.
pub struct Sources<'a> {
    pub folder: &'a Path,
    pub unit: &'a Path,
    pub drop_in: &'a Path,
    pub settings: &'a Path,
    pub resolvers: &'a Path,
}

/// What the machine has of the user of the jobs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Account {
    pub exists: bool,
    /// The start of its new range; `None` when it has one.
    pub range: Option<u64>,
}

/// The commands that set jobs on: the user, its range, the files, and the start of the unit.
#[must_use]
pub fn on_steps(elevation: Elevation, sources: &Sources<'_>, account: Account) -> Vec<Step> {
    let copy = |mode: &str, source: &Path, target: &str| {
        let mut args = words(&["-D", "-o", "root", "-g", "root", "-m", mode]);
        args.extend([source.to_string_lossy().into_owned(), target.to_owned()]);
        step(elevation, INSTALL, args)
    };
    let mut steps = Vec::new();
    if !account.exists {
        let user = [
            "--system",
            "--user-group",
            "--no-create-home",
            "--home-dir",
            HOME,
        ];
        let mut args = words(&user);
        args.extend(words(&["--shell", NOLOGIN, USER]));
        steps.push(step(elevation, USERADD, args));
    }
    if let Some(start) = account.range {
        let range = format!("{start}-{}", start + RANGE - 1);
        let args = words(&["--add-subuids", &range, "--add-subgids", &range, USER]);
        steps.push(step(elevation, USERMOD, args));
    }
    steps.extend([
        copy("0755", &sources.folder.join(PROGRAM_NAME), PROGRAM),
        copy("0644", sources.settings, SETTINGS),
        copy("0644", sources.resolvers, RESOLVERS),
        copy("0644", sources.unit, UNIT_FILE),
        copy("0644", sources.drop_in, DROP_IN),
        step(elevation, SYSTEMCTL, words(&["daemon-reload"])),
        step(elevation, SYSTEMCTL, words(&["enable", UNIT])),
        step(elevation, SYSTEMCTL, words(&["restart", UNIT])),
    ]);
    steps
}

/// The commands that set jobs off: the unit stops, which ends each job and its container; the
/// folder of the jobs goes with each job folder and container that a killed program left
/// (PRO-066), and the unit, the program and its settings go. The user of the jobs and its range
/// stay, so that a new `on` gives it no second range.
#[must_use]
pub fn off_steps(elevation: Elevation) -> Vec<Step> {
    let mut stop = step(elevation, SYSTEMCTL, words(&["disable", "--now", UNIT]));
    stop.may_fail = true;
    vec![
        stop,
        step(
            elevation,
            REMOVE,
            words(&["-rf", "--one-file-system", "--", HOME]),
        ),
        step(
            elevation,
            REMOVE,
            words(&["-f", UNIT_FILE, DROP_IN, PROGRAM, SETTINGS, RESOLVERS]),
        ),
        step(elevation, SYSTEMCTL, words(&["daemon-reload"])),
    ]
}

fn words(args: &[&str]) -> Vec<String> {
    args.iter().map(|arg| (*arg).to_owned()).collect()
}
