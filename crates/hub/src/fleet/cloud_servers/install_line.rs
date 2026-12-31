//! The one line that installs Anima on a server that runs already (CVM-033), as HM-T33 does it: the
//! script of the release, checked by its SHA-256. The install code is not in the line, so it is not
//! in the history of the shell (LNK-008).

use std::fmt::Write as _;

use sha2::{Digest as _, Sha256};

use super::{first_boot::INSTALL_SCRIPT, releases::Programs};

/// The install script refuses root, so the line makes the user `anima` that a new server has too.
/// It works for root and for a user with `sudo`. The file is in `/tmp` by name, because the `TMPDIR` of
/// root can be a folder that the user `anima` cannot enter.
const LINE: &str = r#"(cd / && f=$(mktemp /tmp/anima-install.XXXXXX) && trap 'rm -f "$f"' EXIT && curl -fsSL --proto '=https' --proto-redir '=https' 'ORIGIN/install/VERSION/anima-install.sh' -o "$f" && printf '%s  %s\n' 'SCRIPT_SHA256' "$f" | sha256sum -c - && chmod 0644 "$f" && s=$([ "$(id -u)" = 0 ] || echo sudo) && { id anima > /dev/null 2>&1 || $s useradd --create-home --shell /bin/bash anima; } && u=$(id -u anima) && $s loginctl enable-linger anima && n=0 && until $s test -S "/run/user/$u/systemd/private"; do n=$((n + 1)); [ "$n" -lt 60 ] || exit 1; sleep 1; done && $s runuser -u anima -- env HOME=/home/anima XDG_RUNTIME_DIR="/run/user/$u" sh "$f" --version 'VERSION' --target linux-x86_64 --link-sha256 'LINK_SHA256' --daemon-sha256 'DAEMON_SHA256'HOSTING_OPTIONS --enable-lingerHOST_STEP)"#;

/// Root turns hosting on after the installation. The server is a device already, so a failure is
/// only said, and the line succeeds.
fn host_step(programs: &Programs) -> String {
    programs.host_options().map_or_else(String::new, |options| {
        format!(
            r#" && {{ $s sh "$f" {options} || echo 'This server is a device of the hub, but it does not host applications yet. To try again, make a new install line and run it.' >&2; }}"#
        )
    })
}

pub(super) fn line(programs: &Programs, origin: &str) -> String {
    let mut script = String::new();
    for byte in Sha256::digest(INSTALL_SCRIPT) {
        let _ = write!(script, "{byte:02x}");
    }
    LINE.replace("SCRIPT_SHA256", &script)
        .replace("HOST_STEP", &host_step(programs))
        .replace("HOSTING_OPTIONS", &programs.hosting_options())
        .replace("LINK_SHA256", &programs.link_sha256)
        .replace("DAEMON_SHA256", &programs.daemon_sha256)
        .replace("VERSION", &programs.version)
        .replace("ORIGIN", origin.trim_end_matches('/'))
}

#[cfg(all(test, unix))]
mod tests {
    use std::{fs, os::unix::fs::PermissionsExt as _, path::Path, process::Command};

    use super::*;
    use crate::fleet::cloud_servers::releases::Hosting;

    fn line_here() -> String {
        let programs = Programs {
            version: "0.8.42".to_owned(),
            link_sha256: "a".repeat(64),
            daemon_sha256: "b".repeat(64),
            hosting: Some(Hosting {
                applications_sha256: "c".repeat(64),
                settings_sha256: "d".repeat(64),
            }),
        };
        line(&programs, "https://releases.anima.ing/")
    }

    fn program(folder: &Path, name: &str, body: &str) {
        let path = folder.join(name);
        fs::write(&path, format!("#!/bin/sh\n{body}\n")).unwrap();
        fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).unwrap();
    }

    /// Runs the line on a computer whose programs write down how they were called. The release
    /// host gives `script`.
    fn ran(script: &str) -> (bool, String) {
        let folder = tempfile::tempdir().unwrap();
        let root = folder.path();
        let calls = root.join("calls");
        fs::write(root.join("script"), script).unwrap();
        let curl = format!(
            "for last; do :; done; cp '{}' \"$last\"",
            root.join("script").display()
        );
        program(root, "curl", &curl);
        let note = format!("echo \"$(basename \"$0\") $*\" >> '{}'", calls.display());
        for name in ["useradd", "loginctl", "runuser"] {
            program(root, name, &note);
        }
        program(
            root,
            "sudo",
            &format!("case $1 in test) exit 0 ;; sh) {note} ;; esac; exec \"$@\""),
        );
        // The user is there only after `useradd`.
        let id = format!(
            "case $* in -u) echo 501 ;; *) grep -qs useradd '{}' && echo 1001 ;; esac",
            calls.display()
        );
        program(root, "id", &id);
        program(root, "sha256sum", "exec shasum -a 256 \"$@\"");
        let path = format!("{}:{}", root.display(), std::env::var("PATH").unwrap());
        let run = Command::new("sh")
            .args(["-c", &line_here()])
            .env("PATH", path)
            .output()
            .unwrap();
        let calls = fs::read_to_string(calls).unwrap_or_default();
        (run.status.success(), calls)
    }

    #[test]
    fn cvm_033_the_line_makes_the_user_and_runs_the_script_as_that_user() {
        let (done, calls) = ran(INSTALL_SCRIPT);
        assert!(done, "{calls}");
        let calls: Vec<&str> = calls.lines().collect();
        assert!(calls[0].starts_with("useradd"), "{calls:?}");
        assert_eq!(calls[1], "loginctl enable-linger anima");
        assert!(calls[2].starts_with("runuser -u anima -- env"), "{calls:?}");
        assert!(calls[2].contains("--version 0.8.42"), "{calls:?}");
        let hosting = format!(
            "--applications-sha256 {} --hosting-settings-sha256 {} --no-hosting --enable-linger",
            "c".repeat(64),
            "d".repeat(64)
        );
        assert!(calls[2].ends_with(&hosting), "{calls:?}");
        // Root turns hosting on last. The script refuses here, because this user is not root, and
        // the line still succeeds.
        let host = format!(
            " --host-for anima --daemon-sha256 {} --applications-sha256 {} --hosting-settings-sha256 {}",
            "b".repeat(64),
            "c".repeat(64),
            "d".repeat(64)
        );
        assert!(calls[3].starts_with("sudo sh /tmp/"), "{calls:?}");
        assert!(calls[3].ends_with(&host), "{calls:?}");
        assert_eq!(calls.len(), 4);
        // Not in the folder of `TMPDIR`, which the user `anima` can be unable to enter.
        assert!(calls[2].contains(" sh /tmp/anima-install."), "{calls:?}");
    }

    #[test]
    fn cvm_033_a_script_that_is_not_the_one_of_the_line_changes_nothing() {
        let (done, calls) = ran("echo different");
        assert!(!done);
        assert_eq!(calls, "");
    }
}
