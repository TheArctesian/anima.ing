//! The admin step of the native jobs of a Mac (task W4-mac; PRO-022, PRO-024, PRO-068):
//! `anima-daemon jobs on` makes the build user, a hidden role account of a group of its own, puts
//! the jobs program, its settings and its launch daemon in place, and starts it; this file of root
//! is the setting "native jobs", which the hub cannot set. `anima-daemon jobs off` takes them out
//! and keeps the build user. Fixed commands only, through `sudo`, as on Linux (R-327).

use std::path::Path;

use daemon_core::work::{
    container::MachineLimits,
    native::{ANCHOR, BUILD_USER, HOME, JOBS, ROOT, SETTINGS},
};

use super::{plan::BOOTSTRAP_RETRIES, step::Step};

#[cfg(target_os = "macos")]
pub mod offer;
#[cfg(test)]
mod tests;

pub const QUESTION_ON: &str = "Set native jobs on with sudo? [y/N] ";
pub const QUESTION_OFF: &str = "Set native jobs off with sudo? [y/N] ";

/// The program file of the jobs program beside the daemon program.
pub const PROGRAM_NAME: &str = "anima-jobs";

pub const LABEL: &str = "ing.anima.jobs";

/// The file of the launch daemon.
pub const PLIST: &str = "/Library/LaunchDaemons/ing.anima.jobs.plist";

pub const PLIST_TEXT: &str = include_str!("../../units/ing.anima.jobs.plist");

/// The folder of the programs that run as root. Each folder above it is a folder of root on each
/// Mac; a folder below `/usr/local` can be of the person (Homebrew).
const HELPERS: &str = "/Library/PrivilegedHelperTools";

/// The jobs program, in the folder of the programs that run as root.
pub const PROGRAM: &str = "/Library/PrivilegedHelperTools/ing.anima.jobs";

/// The IDs that the step gives to the build user and its group: the range of the role accounts of
/// macOS that Apple leaves to other programs.
pub const IDS: std::ops::Range<u32> = 400..500;

const SUDO: &str = "/usr/bin/sudo";
const DSCL: &str = "/usr/bin/dscl";
const INSTALL: &str = "/usr/bin/install";
const LAUNCHCTL: &str = "/bin/launchctl";
const PKILL: &str = "/usr/bin/pkill";
const CHFLAGS: &str = "/usr/bin/chflags";
const REMOVE: &str = "/bin/rm";
const PFCTL: &str = "/sbin/pfctl";

/// The IDs in the text of `dscl . -list /Users UniqueID` or `/Groups PrimaryGroupID`.
fn ids(text: &str) -> impl Iterator<Item = u32> + '_ {
    text.lines()
        .filter_map(|line| line.split_whitespace().nth(1)?.parse().ok())
}

/// The ID of the user `name` in the text of `dscl . -list /Users UniqueID`.
#[must_use]
pub fn id_of(users: &str, name: &str) -> Option<u32> {
    users.lines().find_map(|line| {
        let mut words = line.split_whitespace();
        (words.next()? == name).then(|| words.next()?.parse().ok())?
    })
}

/// The lowest ID of [`IDS`] that no user and no group has, so that the build user and its group
/// share one number. `None` when each is taken.
#[must_use]
pub fn free_id(users: &str, groups: &str) -> Option<u32> {
    let taken: Vec<u32> = ids(users).chain(ids(groups)).collect();
    IDS.into_iter().find(|id| !taken.contains(id))
}

/// The settings of the jobs program: the user of the daemon that it takes, the folder of the daemon,
/// which a job must not read also when it is not in the home folder of the person, and the limits
/// of the machine.
#[must_use]
pub fn settings_text(daemon_uid: u32, daemon_home: &Path) -> String {
    let settings = serde_json::json!({
        "daemonUid": daemon_uid,
        "hidden": [daemon_home],
        "limits": MachineLimits::default(),
    });
    format!("{settings}\n")
}

/// The files that `on` copies from: the program beside the daemon program, and private temporary
/// files with the texts of this module.
pub struct Sources<'a> {
    pub folder: &'a Path,
    pub settings: &'a Path,
    pub plist: &'a Path,
}

fn sudo(program: &str, args: &[&str]) -> Step {
    let mut words = vec![program];
    words.extend_from_slice(args);
    Step::new(SUDO, &words)
}

/// The commands that make the build user and its group with the ID `id`: hidden, with no login
/// shell, no password and the fixed home folder.
#[must_use]
pub fn account_steps(id: u32) -> Vec<Step> {
    let id = id.to_string();
    let group = format!("/Groups/{BUILD_USER}");
    let user = format!("/Users/{BUILD_USER}");
    let mut steps = vec![sudo(DSCL, &[".", "-create", &group])];
    for (key, value) in [("PrimaryGroupID", id.as_str()), ("Password", "*")] {
        steps.push(sudo(DSCL, &[".", "-create", &group, key, value]));
    }
    steps.push(sudo(DSCL, &[".", "-create", &user]));
    for (key, value) in [
        ("UniqueID", id.as_str()),
        ("PrimaryGroupID", id.as_str()),
        ("UserShell", "/usr/bin/false"),
        ("NFHomeDirectory", HOME),
        ("RealName", "Anima build user"),
        ("Password", "*"),
        ("IsHidden", "1"),
    ] {
        steps.push(sudo(DSCL, &[".", "-create", &user, key, value]));
    }
    steps
}

/// The commands that set native jobs on for the build user `id`: the folders, the files, and
/// the start of the launch daemon.
#[must_use]
pub fn on_steps(sources: &Sources<'_>, id: u32) -> Vec<Step> {
    let id = id.to_string();
    let folder = |mode: &str, path: &str| {
        sudo(
            INSTALL,
            &["-d", "-o", "root", "-g", "wheel", "-m", mode, path],
        )
    };
    let copy = |mode: &str, source: &Path, target: &str| {
        let source = source.to_string_lossy();
        sudo(
            INSTALL,
            &["-o", "root", "-g", "wheel", "-m", mode, &source, target],
        )
    };
    let mut stop = sudo(LAUNCHCTL, &["bootout", &format!("system/{LABEL}")]);
    stop.may_fail = true;
    let mut start = sudo(LAUNCHCTL, &["bootstrap", "system", PLIST]);
    start.retries = BOOTSTRAP_RETRIES;
    vec![
        folder("0711", ROOT),
        folder("0711", JOBS),
        sudo(INSTALL, &["-d", "-o", &id, "-g", &id, "-m", "0700", HOME]),
        folder("1755", HELPERS),
        copy("0755", &sources.folder.join(PROGRAM_NAME), PROGRAM),
        folder("0755", "/private/etc/anima"),
        copy("0644", sources.settings, SETTINGS),
        copy("0644", sources.plist, PLIST),
        stop,
        start,
    ]
}

/// The commands that set native jobs off: the launch daemon stops, each process of the build user
/// ends, the folder of the jobs goes with each job folder that a killed program left (PRO-066),
/// and the rules of the firewall, the program, its settings and the launch daemon go. When the
/// build user `build_user` exists, launchd first takes out each job of its domain, so that no job of
/// launchd starts a process of that user later. The build user stays, so that a new `on` gives it
/// the same ID.
#[must_use]
pub fn off_steps(build_user: Option<u32>) -> Vec<Step> {
    let mut stop = sudo(LAUNCHCTL, &["bootout", &format!("system/{LABEL}")]);
    stop.may_fail = true;
    let domain = build_user.map(|id| {
        let mut domain = sudo(LAUNCHCTL, &["bootout", &format!("user/{id}")]);
        domain.may_fail = true;
        domain
    });
    let mut end = sudo(PKILL, &["-KILL", "-U", BUILD_USER]);
    end.may_fail = true;
    let mut flags = sudo(CHFLAGS, &["-R", "-P", "nouchg,nouappnd", ROOT]);
    flags.may_fail = true;
    let mut rules = sudo(PFCTL, &["-a", ANCHOR, "-F", "all"]);
    rules.may_fail = true;
    [Some(stop), domain, Some(end)]
        .into_iter()
        .flatten()
        .chain([
            flags,
            sudo(REMOVE, &["-rf", "--", ROOT]),
            rules,
            sudo(REMOVE, &["-f", PLIST, PROGRAM, SETTINGS]),
        ])
        .collect()
}
