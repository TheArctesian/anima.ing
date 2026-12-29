//! The admin step of "Manage applications" on a Mac (task H32; contract K10 Sections 6.4.1 and
//! 6.4.2; R-246, `R-799`). Docker Desktop is an engine of a user: the applications program
//! runs as that user, as a launch daemon with the user's name. The administrator installs the two
//! programs, the settings file and the launch daemon, so that the user cannot write them; the
//! folders of the applications stay below the home folder, which Docker Desktop shares
//! (`R-807`); the unit is a launch daemon (`R-806`). Fixed commands only: no argument comes from outside this program but the paths
//! it found, the user id and the user name that the operating system gives.

use std::path::{Path, PathBuf};

use super::{
    plan::BOOTSTRAP_RETRIES,
    staged::MAC,
    step::{Question, Step},
};

pub mod docker;
#[cfg(target_os = "macos")]
mod facts;
#[cfg(target_os = "macos")]
pub mod offer;
#[cfg(target_os = "macos")]
mod prepare;
#[cfg(target_os = "macos")]
mod root;
#[cfg(test)]
mod tests;
#[cfg(target_os = "macos")]
mod words;

pub const QUESTION_ON: &str = "Set Manage applications on with sudo? [y/N] ";
/// Setup sets it on unless the person refuses: Enter is yes.
pub const QUESTION_SETUP: Question<'static> = Question {
    text: "Set this Mac up to host applications? [Y/n] ",
    enter: true,
};
/// The question before newer programs replace the ones that run.
pub const QUESTION_UPDATE: Question<'static> = Question {
    text: "Update the hosting programs with sudo? [Y/n] ",
    enter: true,
};
pub const QUESTION_OFF: &str = "Set Manage applications off with sudo? [y/N] ";

/// The program file of the applications program beside the daemon program.
pub const PROGRAM_NAME: &str = "anima-applications";

/// The settings command of the administrator beside the daemon program.
pub const SETTINGS_NAME: &str = "anima-hosting-settings";

pub const LABEL: &str = "ing.anima.applications";

/// The file of the launch daemon: the sign that "Manage applications" is on.
pub const PLIST: &str = "/Library/LaunchDaemons/ing.anima.applications.plist";

pub const PLIST_TEXT: &str = include_str!("../../units/ing.anima.applications.plist");

/// The folder of the programs that root installs. Each folder above it is a folder of root on
/// each Mac; a folder below `/usr/local` can be of the person (Homebrew).
const HELPERS: &str = "/Library/PrivilegedHelperTools";

pub const PROGRAM: &str = "/Library/PrivilegedHelperTools/ing.anima.applications";

pub const SETTINGS_PROGRAM: &str = "/Library/PrivilegedHelperTools/ing.anima.hosting-settings";

const SETTINGS_FOLDER: &str = "/private/etc/anima";

/// The settings of root, which the program of the user only reads (Section 6.4.2).
pub const SETTINGS: &str = "/private/etc/anima/applications.json";

/// The longest path of a Unix socket that a Mac accepts, with its end byte.
pub const LONGEST_SOCKET: usize = 103;

const SUDO: &str = "/usr/bin/sudo";
const INSTALL: &str = "/usr/bin/install";
const LAUNCHCTL: &str = "/bin/launchctl";
const REMOVE: &str = "/bin/rm";
const CODESIGN: &str = "/usr/bin/codesign";

/// Where Docker Desktop, then Homebrew, put the `docker` program.
const DOCKER: &[&str] = &[
    "/Applications/Docker.app/Contents/Resources/bin/docker",
    "/usr/local/bin/docker",
    "/opt/homebrew/bin/docker",
];

/// Where Docker Desktop, then Homebrew, put the Compose plug-in.
const COMPOSE: &[&str] = &[
    "/Applications/Docker.app/Contents/Resources/cli-plugins/docker-compose",
    "/usr/local/lib/docker/cli-plugins/docker-compose",
    "/opt/homebrew/lib/docker/cli-plugins/docker-compose",
];

/// The sockets of an engine of the user, below the home folder: Docker Desktop (measured, H30),
/// then Colima and `OrbStack` (from their documentation, not measured).
const SOCKETS: &[&str] = &[
    ".docker/run/docker.sock",
    ".colima/default/docker.sock",
    ".orbstack/run/docker.sock",
];

/// The engine that the settings record.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Engine {
    pub socket: PathBuf,
    pub docker: &'static str,
    pub compose: &'static str,
}

/// The first socket below `home` for which `is_engine` is true, with the first `docker` and the
/// first Compose program for which `exists` is true.
#[must_use]
pub fn engine(
    home: &Path,
    is_engine: impl Fn(&Path) -> bool,
    exists: impl Fn(&str) -> bool,
) -> Option<Engine> {
    let first = |list: &[&'static str]| list.iter().copied().find(|path| exists(path));
    Some(Engine {
        socket: SOCKETS
            .iter()
            .map(|socket| home.join(socket))
            .find(|socket| is_engine(socket))?,
        docker: first(DOCKER)?,
        compose: first(COMPOSE)?,
    })
}

/// What is there when the person uses Colima or `OrbStack`, also when it does not run, below the
/// home folder.
const OTHER_ENGINES: &[&str] = &[
    ".colima/default/docker.sock",
    ".colima/default/colima.yaml",
    ".orbstack/run/docker.sock",
];
const ORBSTACK: &str = "/Applications/OrbStack.app";

/// Whether an engine that is not Docker Desktop is installed for the user with the home folder
/// `home`. When no engine runs, Anima cannot know which one the person uses.
#[must_use]
pub fn has_other_engine(home: &Path, exists: impl Fn(&Path) -> bool) -> bool {
    OTHER_ENGINES.iter().any(|path| exists(&home.join(path))) || exists(Path::new(ORBSTACK))
}

/// The folders of the user that the applications program uses, below the home folder: they must
/// be in a folder that Docker Desktop shares, and only the user can write them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Folders {
    /// The parent of the three, which the user makes first.
    pub base: PathBuf,
    /// The private folder of the applications.
    pub root: PathBuf,
    /// The configuration folder of Docker for the program, with an empty `config.json`.
    pub client: PathBuf,
    /// The folder of the socket between the daemon and the program.
    pub socket: PathBuf,
    /// The file of the standard error of the program.
    pub log: PathBuf,
}

impl Folders {
    #[must_use]
    pub fn of(home: &Path) -> Self {
        let base = home.join("Library/Application Support/anima-applications");
        Self {
            root: base.join("applications"),
            client: base.join("docker-client"),
            socket: base.join("socket"),
            log: home.join("Library/Logs/Anima/anima-applications.log"),
            base,
        }
    }

    /// The record of the pair of a hub, which a new "on" deletes (Section 6.4.2).
    #[must_use]
    pub fn pair(&self) -> PathBuf {
        self.root.join("control/hub-pair.json")
    }

    /// The socket of the program: a Mac refuses a longer path than [`LONGEST_SOCKET`].
    #[must_use]
    pub fn control_socket(&self) -> Option<PathBuf> {
        let socket = self.socket.join("control.sock");
        (socket.as_os_str().len() <= LONGEST_SOCKET).then_some(socket)
    }
}

/// The text of the launch daemon for the user `user` with `folders`. Each value is escaped for
/// XML; `None` when a value is not a path or a name that the plist can hold.
#[must_use]
pub fn plist_text(user: &str, folders: &Folders) -> Option<String> {
    let valid_user = !user.is_empty()
        && user
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || b"._-".contains(&byte));
    if !valid_user {
        return None;
    }
    let mut text = PLIST_TEXT.replace("{{USER}}", user);
    for (name, path) in [
        ("{{CLIENT}}", &folders.client),
        ("{{ROOT}}", &folders.root),
        ("{{SOCKET}}", &folders.socket),
        ("{{LOG}}", &folders.log),
    ] {
        text = text.replace(name, &escaped(path.to_str()?)?);
    }
    Some(text)
}

/// The text for XML, or `None` for a control character.
fn escaped(text: &str) -> Option<String> {
    if text.chars().any(char::is_control) {
        return None;
    }
    Some(
        text.replace('&', "&amp;")
            .replace('<', "&lt;")
            .replace('>', "&gt;"),
    )
}

/// The name of the copy of the text of the launch daemon in the folder of root.
const STAGED_PLIST: &str = "applications.plist";

/// The command that makes [`HELPERS`], where the folder of root for the copies is too.
#[must_use]
pub fn helpers_step() -> Step {
    Step::new(
        INSTALL,
        &["-d", "-o", "root", "-g", "wheel", "-m", "1755", HELPERS],
    )
}

/// The commands that check the copies of the two programs against `requirement`, the code
/// requirement of the team of the daemon, before root installs or runs them.
#[must_use]
pub fn signature_steps(requirement: &str) -> [Step; 2] {
    let test = format!("-R={requirement}");
    [PROGRAM_NAME, SETTINGS_NAME]
        .map(|name| Step::new(CODESIGN, &["--verify", "--strict", &test, &MAC.path(name)]))
}

fn copy(mode: &str, name: &str, target: &str) -> Step {
    let source = MAC.path(name);
    Step::new(
        INSTALL,
        &["-o", "root", "-g", "wheel", "-m", mode, &source, target],
    )
}

/// The commands, as root, that set "Manage applications" on for the user `uid` with `engine`, from
/// the copies of root ([`MAC`]).
#[must_use]
pub fn on_steps(engine: &Engine, uid: u32) -> Vec<Step> {
    let mut steps = vec![
        copy("0755", PROGRAM_NAME, PROGRAM),
        copy("0755", SETTINGS_NAME, SETTINGS_PROGRAM),
    ];
    steps.extend(settings_steps(engine, uid));
    steps.extend([copy("0644", STAGED_PLIST, PLIST), stop_step()]);
    // The file of the launch daemon says that it is on, so it goes when the start fails.
    steps.push(Step {
        undo: &[PLIST],
        ..start_step()
    });
    steps
}

/// The commands, as root, that replace the programs and the launch daemon from the copies of root
/// and start it again. The settings, the applications and the pair of the hub stay.
#[must_use]
pub fn update_steps() -> Vec<Step> {
    vec![
        stop_step(),
        copy("0755", PROGRAM_NAME, PROGRAM),
        copy("0755", SETTINGS_NAME, SETTINGS_PROGRAM),
        copy("0644", STAGED_PLIST, PLIST),
        start_step(),
    ]
}

fn stop_step() -> Step {
    let mut stop = Step::new(LAUNCHCTL, &["bootout", &format!("system/{LABEL}")]);
    stop.may_fail = true;
    stop
}

fn start_step() -> Step {
    let mut start = Step::new(LAUNCHCTL, &["bootstrap", "system", PLIST]);
    start.retries = BOOTSTRAP_RETRIES;
    start
}

/// The settings of root for `engine` and the user `uid`, written again from the start.
fn settings_steps(engine: &Engine, uid: u32) -> [Step; 3] {
    let socket = engine.socket.to_string_lossy();
    let uid = uid.to_string();
    [
        Step::new(
            INSTALL,
            &[
                "-d",
                "-o",
                "root",
                "-g",
                "wheel",
                "-m",
                "0755",
                SETTINGS_FOLDER,
            ],
        ),
        Step::new(REMOVE, &["-f", SETTINGS]),
        Step::new(
            SETTINGS_PROGRAM,
            &[
                "--enable-user",
                SETTINGS,
                &socket,
                engine.docker,
                engine.compose,
                "--user",
                &uid,
            ],
        ),
    ]
}

/// The commands, as root, that set "Manage applications" off: the launch daemon stops, and it,
/// the two programs and the settings go. Each application that Anima installed keeps running, with
/// its files in the folder of the user (SF-030).
#[must_use]
pub fn off_steps() -> Vec<Step> {
    vec![
        stop_step(),
        Step::new(REMOVE, &["-f", PLIST, PROGRAM, SETTINGS_PROGRAM, SETTINGS]),
    ]
}

/// The `AppleScript` that runs `script` as root after the password in the window of the system.
#[must_use]
pub fn apple_script(script: &str, prompt: &str) -> String {
    let literal = script
        .replace('\\', "\\\\")
        .replace('"', "\\\"")
        .replace('\n', "\\n");
    format!("do shell script \"{literal}\" with prompt \"{prompt}\" with administrator privileges")
}
