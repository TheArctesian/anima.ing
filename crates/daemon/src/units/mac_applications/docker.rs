//! Docker Desktop on a Mac that has no Docker engine: the fixed commands, as root, that download
//! it from Docker, check its signature, install it, and start it for the user. They run after the
//! person agreed, before the commands of [`super::on_steps`].

use std::path::{Path, PathBuf};
use std::time::Duration;

use super::{CODESIGN, Engine, INSTALL, LAUNCHCTL, REMOVE, SUDO};
use crate::units::step::Step;

/// The application that Docker Desktop installs.
pub const APPLICATION: &str = "/Applications/Docker.app";

/// What the window of the system says above the password when Docker is missing.
pub const PROMPT: &str = "Anima sets this Mac up to host applications. It installs Docker Desktop, which takes some minutes, and accepts the Docker Subscription Service Agreement for you (docker.com/legal).";

/// The code requirement of the team of Docker Inc.
const REQUIREMENT: &str =
    "-R=anchor apple generic and certificate leaf[subject.OU] = \"9BNSXJN65R\"";

/// Of root, so that no program of the user changes the file between its check and its use.
const WORK: &str = "/Library/PrivilegedHelperTools/ing.anima.docker-install";
const IMAGE: &str = "/Library/PrivilegedHelperTools/ing.anima.docker-install/Docker.dmg";
const MOUNT: &str = "/Library/PrivilegedHelperTools/ing.anima.docker-install/mount";
const MOUNTED: &str = "/Library/PrivilegedHelperTools/ing.anima.docker-install/mount/Docker.app";
const MOUNTED_INSTALL: &str = "/Library/PrivilegedHelperTools/ing.anima.docker-install/mount/Docker.app/Contents/MacOS/install";

const CURL: &str = "/usr/bin/curl";
const HDIUTIL: &str = "/usr/bin/hdiutil";
const OPEN: &str = "/usr/bin/open";
const TEST: &str = "/bin/test";

/// The image is above 600 MB, and the installer copies several GB.
const PATIENCE: Duration = Duration::from_mins(30);

/// The first start of Docker Desktop makes its virtual machine: about five minutes at most.
const ENGINE_WAIT: &[Duration] = &[Duration::from_secs(2); 150];

/// The login item of the user that opens Docker Desktop, which does not open itself after a
/// restart of the Mac by default.
pub const LOGIN_LABEL: &str = "ing.anima.docker";

pub const LOGIN_TEXT: &str = include_str!("../../../units/ing.anima.docker.plist");

/// Below the home folder.
#[must_use]
pub fn login_file(home: &Path) -> PathBuf {
    home.join("Library/LaunchAgents/ing.anima.docker.plist")
}

/// The engine of Docker Desktop for the user with the home folder `home`, before it runs.
#[must_use]
pub fn desktop(home: &Path) -> Engine {
    Engine {
        socket: home.join(super::SOCKETS[0]),
        docker: super::DOCKER[0],
        compose: super::COMPOSE[0],
    }
}

/// The download of Docker for the processor of this Mac.
#[must_use]
pub fn address(apple_silicon: bool) -> &'static str {
    if apple_silicon {
        "https://desktop.docker.com/mac/main/arm64/Docker.dmg"
    } else {
        "https://desktop.docker.com/mac/main/amd64/Docker.dmg"
    }
}

/// The commands that install Docker Desktop from `address` for the user `user`.
#[must_use]
pub fn install_steps(address: &str, user: &str) -> Vec<Step> {
    let mut download = Step::new(
        CURL,
        &[
            "-fsSL",
            "--proto",
            "=https",
            "--proto-redir",
            "=https",
            "--retry",
            "3",
            "-o",
            IMAGE,
            address,
        ],
    );
    download.patience = Some(PATIENCE);
    let user = format!("--user={user}");
    let mut install = Step::new(MOUNTED_INSTALL, &["--accept-license", &user]);
    install.patience = Some(PATIENCE);
    let mut steps = clean_steps();
    steps.extend([
        Step::new(
            INSTALL,
            &["-d", "-o", "root", "-g", "wheel", "-m", "0700", WORK, MOUNT],
        ),
        download,
        Step::new(
            HDIUTIL,
            &[
                "attach",
                "-quiet",
                "-nobrowse",
                "-readonly",
                "-mountpoint",
                MOUNT,
                IMAGE,
            ],
        ),
        Step::new(
            CODESIGN,
            &["--verify", "--deep", "--strict", REQUIREMENT, MOUNTED],
        ),
        install,
    ]);
    steps.extend(clean_steps());
    steps
}

/// The commands that remove what an install leaves, also after a failure.
#[must_use]
pub fn clean_steps() -> Vec<Step> {
    let mut detach = Step::new(HDIUTIL, &["detach", "-quiet", "-force", MOUNT]);
    let mut remove = Step::new(REMOVE, &["-rf", WORK]);
    detach.may_fail = true;
    remove.may_fail = true;
    vec![detach, remove]
}

/// The commands that open Docker Desktop in the session of the user `uid` and wait for `engine`.
#[must_use]
pub fn start_steps(engine: &Engine, uid: u32) -> Vec<Step> {
    let session = uid.to_string();
    let user = format!("#{uid}");
    let mut ready = Step::new(TEST, &["-S", &engine.socket.to_string_lossy()]);
    ready.retries = ENGINE_WAIT;
    vec![
        Step::new(
            LAUNCHCTL,
            &[
                "asuser",
                &session,
                SUDO,
                "-n",
                "-H",
                "-u",
                &user,
                OPEN,
                "-g",
                "-a",
                APPLICATION,
            ],
        ),
        ready,
    ]
}
