//! The admin step of the jobs program (task W4 of the projects and builds plan; PRO-065):
//! `anima-daemon jobs on` makes the system user of the jobs with a range of subordinate IDs of its
//! own, installs the jobs program, and has the installed program write its settings and its units
//! as root (`anima-jobs setup`); `anima-daemon jobs off` takes them out. Fixed commands only, as the
//! model launcher (R-327); no file of the person reaches root (SF-NEW-jobsadmin): the program must be
//! a file of root in folders of root, and its arguments are the user ID of the daemon and the
//! addresses of the hub.

use std::{net::IpAddr, path::Path};

use anima_jobs::unit::{disk, setup};
use daemon_core::work::socket::USER;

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

/// The path unit that starts the root step of the network rule.
const DENY_PATH_UNIT: &str = "anima-jobs-deny.path";

/// The file of [`UNIT`]: the sign that jobs are on.
pub const UNIT_FILE: &str = setup::UNIT_FILE;

/// The count of subordinate IDs of the user of the jobs.
pub const RANGE: u64 = 65536;

/// The lowest subordinate ID that the step gives, above each ID of a person.
const FIRST: u64 = 100_000;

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

/// What `on` installs from: the jobs program beside the daemon program, a file of root, and the
/// values that the installed program writes into its settings.
pub struct Setup<'a> {
    pub program: &'a Path,
    pub daemon_uid: u32,
    /// The addresses of the hub, which the network rule always denies (PRO-064).
    pub hub: &'a [IpAddr],
}

/// What the machine has of the user of the jobs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Account {
    pub exists: bool,
    /// The start of its new range; `None` when it has one.
    pub range: Option<u64>,
}

/// The commands that set jobs on: the user, its range, the program, the files that the installed
/// program writes as root, the end of the network rule of an earlier start, and the start of the
/// unit.
#[must_use]
pub fn on_steps(elevation: Elevation, setup: &Setup<'_>, account: Account) -> Vec<Step> {
    let mut steps = Vec::new();
    if !account.exists {
        let user = [
            "--system",
            "--user-group",
            "--no-create-home",
            "--home-dir",
            setup::HOME,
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
    let mut install = words(&["-D", "-o", "root", "-g", "root", "-m", "0755"]);
    install.extend([
        setup.program.to_string_lossy().into_owned(),
        setup::PROGRAM.to_owned(),
    ]);
    let mut files = vec!["setup".to_owned(), setup.daemon_uid.to_string()];
    files.extend(setup.hub.iter().map(ToString::to_string));
    // The network rule of an earlier start goes, so that the root step sets it again whole.
    let mut revert = step(elevation, SYSTEMCTL, words(&["revert", UNIT]));
    revert.may_fail = true;
    steps.extend([
        step(elevation, INSTALL, install),
        step(elevation, setup::PROGRAM, files),
        revert,
        step(elevation, SYSTEMCTL, words(&["daemon-reload"])),
        step(elevation, SYSTEMCTL, words(&["enable", UNIT])),
        step(elevation, SYSTEMCTL, words(&["restart", UNIT])),
    ]);
    steps
}

/// The commands that set jobs off: the unit stops, which ends each job and its container and
/// unmounts the file system of the job folders; the network rule of this boot goes; the folders of
/// the jobs go with each job folder and container that a killed program left (PRO-066), and the
/// units, the program and its settings go. The user of the jobs and its range stay, so that a new
/// `on` gives it no second range.
#[must_use]
pub fn off_steps(elevation: Elevation) -> Vec<Step> {
    let mut stop = step(
        elevation,
        SYSTEMCTL,
        words(&["disable", "--now", UNIT, DENY_PATH_UNIT]),
    );
    stop.may_fail = true;
    let mut revert = step(elevation, SYSTEMCTL, words(&["revert", UNIT]));
    revert.may_fail = true;
    vec![
        stop,
        revert,
        step(
            elevation,
            REMOVE,
            words(&["-rf", "--one-file-system", "--", setup::HOME, disk::FOLDER]),
        ),
        step(
            elevation,
            REMOVE,
            words(&[
                "-f",
                setup::UNIT_FILE,
                setup::DENY_UNIT_FILE,
                setup::DENY_PATH_FILE,
                setup::PROGRAM,
                setup::SETTINGS,
                setup::RESOLVERS,
            ]),
        ),
        step(elevation, SYSTEMCTL, words(&["daemon-reload"])),
    ]
}

fn words(args: &[&str]) -> Vec<String> {
    args.iter().map(|arg| (*arg).to_owned()).collect()
}
