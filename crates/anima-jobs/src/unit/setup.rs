//! The files that the admin step `anima-daemon jobs on` installs (PRO-065): root runs the installed
//! jobs program with `setup`, and the program writes each file from the texts that it holds, so
//! that no file of the person reaches root (SF-NEW-jobsadmin). The daemon runs only fixed commands.

use std::{
    fs::{self, DirBuilder, OpenOptions},
    io::{self, Write as _},
    net::IpAddr,
    os::unix::fs::{DirBuilderExt as _, OpenOptionsExt as _},
    path::{Path, PathBuf},
};

use daemon_core::work::container::{Image, MachineLimits};
use nix::fcntl::OFlag;

use crate::settings::Settings;

/// The installed jobs program.
pub const PROGRAM: &str = "/usr/local/libexec/anima/anima-jobs";

/// The settings of the jobs program, which only root can write.
pub const SETTINGS: &str = "/etc/anima/jobs.json";

/// The resolvers of the jobs program.
pub const RESOLVERS: &str = "/etc/anima/jobs-resolv.conf";

/// The unit of the jobs program: the sign that jobs are on.
pub const UNIT_FILE: &str = "/etc/systemd/system/anima-jobs.service";

/// The root step that sets the network rule, and the path unit that starts it.
pub const DENY_UNIT_FILE: &str = "/etc/systemd/system/anima-jobs-deny.service";
pub const DENY_PATH_FILE: &str = "/etc/systemd/system/anima-jobs-deny.path";

/// The home of the user of the jobs: the images and containers of its runtime.
pub const HOME: &str = "/var/lib/anima-jobs";

/// The rootless container runtime.
pub const PODMAN: &str = "/usr/bin/podman";

/// The image of each job: the runner image of GitHub, version 2.338.2, by its digest only, so
/// that the runtime finds it by the digest. A later version of the program names a later one.
pub const IMAGE: &str = "ghcr.io/actions/actions-runner@sha256:6d0b2d80d80f143f77dcb676e50920100bbb547e39e883454d57f45ab8c31300";

/// Public resolvers for the jobs program, so that it never asks a loopback service (PRO-064).
pub const RESOLVERS_TEXT: &str = "nameserver 1.1.1.1\nnameserver 9.9.9.9\n";

pub const UNIT_TEXT: &str = include_str!("../../units/anima-jobs.system.unit");
const DENY_UNIT_TEXT: &str = include_str!("../../units/anima-jobs-deny.system.unit");
const DENY_PATH_TEXT: &str = include_str!("../../units/anima-jobs-deny.path.unit");

/// The settings of the jobs program: the user of the daemon that it takes, the image, the runtime,
/// the limits of the machine and the addresses of the hub that the rule always denies.
///
/// # Panics
/// Never: [`IMAGE`] is a valid image, which a test proves.
#[must_use]
pub fn settings_text(daemon_uid: u32, hub: &[IpAddr]) -> String {
    let settings = Settings {
        daemon_uid,
        image: Image::try_from(IMAGE.to_owned()).expect("the image of the program is valid"),
        podman: PathBuf::from(PODMAN),
        limits: MachineLimits::default(),
        hub: hub.to_vec(),
    };
    format!("{}\n", serde_json::json!(settings))
}

/// Each file of the jobs with its text.
#[must_use]
pub fn files(daemon_uid: u32, hub: &[IpAddr]) -> Vec<(&'static str, String)> {
    vec![
        (SETTINGS, settings_text(daemon_uid, hub)),
        (RESOLVERS, RESOLVERS_TEXT.to_owned()),
        (UNIT_FILE, UNIT_TEXT.to_owned()),
        (DENY_UNIT_FILE, DENY_UNIT_TEXT.to_owned()),
        (DENY_PATH_FILE, DENY_PATH_TEXT.to_owned()),
    ]
}

/// Writes each file under `base` (`/` on the computer), whole: a new file next to it, never through
/// a link, then a rename over the file.
///
/// # Errors
/// When a folder or a file cannot be written.
pub fn write(base: &Path, files: &[(&str, String)]) -> io::Result<()> {
    for (path, text) in files {
        let target = base.join(path.trim_start_matches('/'));
        let folder = target.parent().unwrap_or(base);
        DirBuilder::new()
            .recursive(true)
            .mode(0o755)
            .create(folder)?;
        let next = next_to(&target);
        match fs::remove_file(&next) {
            Err(error) if error.kind() != io::ErrorKind::NotFound => return Err(error),
            _ => {}
        }
        let mut file = OpenOptions::new()
            .write(true)
            .create_new(true)
            .mode(0o644)
            .custom_flags(OFlag::O_NOFOLLOW.bits())
            .open(&next)?;
        file.write_all(text.as_bytes())?;
        file.sync_all()?;
        fs::rename(&next, &target)?;
    }
    Ok(())
}

/// The new file beside `path`, which a rename puts in its place.
pub(crate) fn next_to(path: &Path) -> std::path::PathBuf {
    let mut name = path.file_name().unwrap_or_default().to_os_string();
    name.push(".next");
    path.with_file_name(name)
}
