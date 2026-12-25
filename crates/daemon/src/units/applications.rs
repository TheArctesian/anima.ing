//! The admin step of the applications program (task H32, Section 4.2 of the stage 2 proposal of
//! the hosted applications): `anima-daemon applications on` puts the program, its settings command
//! and its system unit in place and sets "Manage applications" on for the system Docker engine;
//! `anima-daemon applications off` takes them out. Fixed commands only, as the model launcher
//! (R-327), in one root shell; no argument comes from outside this program but the paths it made
//! and the user id that the operating system gives.

use super::staged::LINUX;
use super::step::{Question, Step};

pub mod dialog;
pub mod docker;
mod facts;
pub(crate) mod isolation;
pub mod offer;
#[cfg(test)]
mod tests;
mod words;

/// The question of the terminal before the commands of `on` run.
pub const QUESTION_ON: &str = "Set Manage applications on with sudo? [y/N] ";

/// Setup sets it on unless the person refuses: Enter is yes.
pub const QUESTION_SETUP: Question<'static> = Question {
    text: "Set this machine up to host applications? [Y/n] ",
    enter: true,
};

/// The question of the terminal before the commands of `off` run.
pub const QUESTION_OFF: &str = "Set Manage applications off with sudo? [y/N] ";

/// The question before newer programs replace the ones that run.
pub const QUESTION_UPDATE: Question<'static> = Question {
    text: "Update the hosting programs with sudo? [Y/n] ",
    enter: true,
};

/// The program file of the applications program beside the daemon program.
pub const PROGRAM_NAME: &str = "anima-applications";

/// The settings command of the administrator beside the daemon program.
pub const SETTINGS_NAME: &str = "anima-hosting-settings";

/// The unit of the applications program, as `systemctl` names it.
pub const UNIT: &str = "anima-applications.service";

/// The file of [`UNIT`]: the sign that "Manage applications" is on.
pub const UNIT_FILE: &str = "/etc/systemd/system/anima-applications.service";

/// The text of [`UNIT_FILE`].
pub const UNIT_TEXT: &str = include_str!("../../units/anima-applications.system.unit");

/// The socket of the system Docker engine (Section 4.1: a system engine).
pub const ENGINE_SOCKET: &str = "/run/docker.sock";

/// The Docker client configuration of the program: an empty file, so that no registry login
/// reaches it (SF-041).
pub const CLIENT_CONFIGURATION: &str = "{}\n";

const PROGRAM: &str = "/usr/local/libexec/anima/anima-applications";
const SETTINGS: &str = "/usr/local/libexec/anima/anima-hosting-settings";
const ROOT: &str = "/var/lib/anima-applications";
const CLIENT_FILE: &str = "/etc/anima/docker-client/config.json";
const INSTALL: &str = "/usr/bin/install";
const REMOVE: &str = "/usr/bin/rm";
const SYSTEMCTL: &str = "/usr/bin/systemctl";

/// The places where a Docker package of a Linux distribution puts `docker`.
const DOCKER: &[&str] = &["/usr/bin/docker", "/usr/local/bin/docker"];

/// The places where a Docker package puts the Compose program, the plug-in first.
const COMPOSE: &[&str] = &[
    "/usr/libexec/docker/cli-plugins/docker-compose",
    "/usr/lib/docker/cli-plugins/docker-compose",
    "/usr/local/lib/docker/cli-plugins/docker-compose",
    "/usr/bin/docker-compose",
];

/// The paths of the two Docker programs that the settings record.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Programs {
    pub docker: &'static str,
    pub compose: &'static str,
}

/// The first `docker` and the first Compose program for which `exists` is true.
#[must_use]
pub fn programs(exists: impl Fn(&str) -> bool) -> Option<Programs> {
    let first = |list: &[&'static str]| list.iter().copied().find(|path| exists(path));
    Some(Programs {
        docker: first(DOCKER)?,
        compose: first(COMPOSE)?,
    })
}

/// The account whose daemon the applications program accepts on its socket (Section 4.1).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Accepted {
    /// The `anima-daemon` account of a system unit of the daemon.
    SystemAccount,
    /// The person with this user id, whose user unit runs the daemon (R-206).
    Person(u32),
}

/// The accepted account for the user `uid` who runs the command: the system account when the
/// daemon is installed as a system unit, else that user. `None` for root with no system unit:
/// root names no daemon of a person.
#[must_use]
pub const fn accepted(uid: u32, system_daemon: bool) -> Option<Accepted> {
    match (system_daemon, uid) {
        (true, _) => Some(Accepted::SystemAccount),
        (false, 0) => None,
        (false, uid) => Some(Accepted::Person(uid)),
    }
}

/// The name of the copy of [`CLIENT_CONFIGURATION`] in the folder of root.
const STAGED_CLIENT: &str = "config.json";

fn copy(mode: &str, name: &str, target: &str) -> Step {
    let source = LINUX.path(name);
    Step::new(
        INSTALL,
        &[
            "-D", "-o", "root", "-g", "root", "-m", mode, &source, target,
        ],
    )
}

/// The commands, as root, that set "Manage applications" on from the copies of root
/// ([`LINUX`]): the two programs, the private folder of the applications, the client
/// configuration, the unit, the settings, and the start of the unit.
#[must_use]
pub fn on_steps(programs: Programs, accepted: Accepted) -> Vec<Step> {
    let mut settings = Step::new(
        SETTINGS,
        &["--enable", ROOT, programs.docker, programs.compose],
    );
    if let Accepted::Person(uid) = accepted {
        settings.args.extend(["--user".to_owned(), uid.to_string()]);
    }
    let enable = [
        settings,
        Step::new(SYSTEMCTL, &["daemon-reload"]),
        Step::new(SYSTEMCTL, &["enable", "--now", UNIT]),
    ];
    let mut steps = vec![
        copy("0755", PROGRAM_NAME, PROGRAM),
        copy("0755", SETTINGS_NAME, SETTINGS),
        Step::new(
            INSTALL,
            &["-d", "-o", "root", "-g", "root", "-m", "0700", ROOT],
        ),
        copy("0600", STAGED_CLIENT, CLIENT_FILE),
        copy("0644", UNIT, UNIT_FILE),
    ];
    // The unit file says that it is on, so it goes when a later command fails.
    steps.extend(enable.map(|step| Step {
        undo: &[UNIT_FILE],
        ..step
    }));
    steps
}

/// The commands, as root, that replace the programs and the unit from the copies of root and start
/// the unit again. The settings, the applications and the pair of the hub stay.
#[must_use]
pub fn update_steps() -> Vec<Step> {
    vec![
        copy("0755", PROGRAM_NAME, PROGRAM),
        copy("0755", SETTINGS_NAME, SETTINGS),
        copy("0644", UNIT, UNIT_FILE),
        Step::new(SYSTEMCTL, &["daemon-reload"]),
        Step::new(SYSTEMCTL, &["restart", UNIT]),
    ]
}

/// The commands, as root, that set "Manage applications" off: the unit stops, and the unit, the two
/// programs, the settings and the record of the pair of a hub go (Section 4.2: a new "on" pairs
/// again). Each application that Anima installed keeps running, with its files in the private
/// folder (SF-030).
#[must_use]
pub fn off_steps() -> Vec<Step> {
    let mut stop = Step::new(SYSTEMCTL, &["disable", "--now", UNIT]);
    stop.may_fail = true;
    let settings = format!("{ROOT}/settings.json");
    let pair = format!("{ROOT}/control/hub-pair.json");
    vec![
        stop,
        Step::new(
            REMOVE,
            &["-f", UNIT_FILE, PROGRAM, SETTINGS, &settings, &pair],
        ),
        Step::new(SYSTEMCTL, &["daemon-reload"]),
    ]
}
