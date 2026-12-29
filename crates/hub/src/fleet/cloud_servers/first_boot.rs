//! The first boot of a new server (CVM-030): a user of its own runs the install script of the
//! release (HM-T33) with the one-use install code. The code is in a file of root that the script
//! deletes however it ends. Pure.

use std::{
    fmt::Write as _,
    io::{self, Write as _},
};

use base64::{Engine as _, engine::general_purpose::STANDARD};
use flate2::{Compression, write::GzEncoder};
use zeroize::Zeroizing;

use super::releases::Programs;

/// The copy of `deploy/bin/anima-install` in this crate, because the image build of the hub has
/// no `deploy/`; a test holds the two equal.
pub(super) const INSTALL_SCRIPT: &str = include_str!("anima-install.sh");

/// The install script refuses root, so it runs as `anima`, whose units run with no login.
const FIRST_BOOT: &str = r#"#!/bin/sh
set -eu
trap 'rm -f /root/anima-install-code /root/anima-first-boot.sh' EXIT
id anima > /dev/null 2>&1 || useradd --create-home --shell /bin/bash anima
uid=$(id -u anima)
loginctl enable-linger anima
waited=0
until [ -S "/run/user/$uid/systemd/private" ]; do
    waited=$((waited + 1))
    [ "$waited" -lt 60 ] || exit 1
    sleep 1
done
runuser -u anima -- env HOME=/home/anima XDG_RUNTIME_DIR="/run/user/$uid" \
    sh /usr/local/lib/anima-install.sh --version VERSION --target linux-x86_64 \
    --link-sha256 LINK_SHA256 --daemon-sha256 DAEMON_SHA256HOSTING_OPTIONS --enable-linger \
    < /root/anima-install-code
"#;

/// Root turns hosting on after the installation. The server is a device already, so a failure is
/// only said, in the log of cloud-init.
fn host_step(programs: &Programs) -> String {
    programs.host_options().map_or_else(String::new, |options| {
        let command = format!("sh /usr/local/lib/anima-install.sh {options}");
        format!(
            "{command} \\\n    || echo 'This server is a device of the hub, but it does not host \
             applications yet. To try again, run as root: {command}' >&2\n"
        )
    })
}

struct Written {
    path: &'static str,
    mode: &'static str,
    /// Gzip in base64, because AWS takes 16 KB of user data and the install script alone is 15.
    content: Zeroizing<String>,
}

fn files(programs: &Programs, code: &str) -> io::Result<[Written; 3]> {
    let mut first_boot = FIRST_BOOT
        .replace("HOSTING_OPTIONS", &programs.hosting_options())
        .replace("LINK_SHA256", &programs.link_sha256)
        .replace("DAEMON_SHA256", &programs.daemon_sha256)
        .replace("VERSION", &programs.version);
    first_boot.push_str(&host_step(programs));
    let code = Zeroizing::new(format!("{code}\n"));
    Ok([
        Written {
            path: "/usr/local/lib/anima-install.sh",
            mode: "0644",
            content: packed(INSTALL_SCRIPT)?,
        },
        Written {
            path: "/root/anima-install-code",
            mode: "0600",
            content: packed(&code)?,
        },
        Written {
            path: "/root/anima-first-boot.sh",
            mode: "0700",
            content: packed(&first_boot)?,
        },
    ])
}

fn packed(text: &str) -> io::Result<Zeroizing<String>> {
    let mut encoder = GzEncoder::new(Vec::new(), Compression::best());
    encoder.write_all(text.as_bytes())?;
    let bytes = Zeroizing::new(encoder.finish()?);
    Ok(Zeroizing::new(STANDARD.encode(&*bytes)))
}

/// The `#cloud-config` of a server that joins with `code`.
pub(super) fn user_data(programs: &Programs, code: &str) -> io::Result<Zeroizing<String>> {
    let mut text = Zeroizing::new("#cloud-config\nwrite_files:\n".to_owned());
    for file in files(programs, code)? {
        let _ = write!(
            text,
            "  - path: {}\n    permissions: '{}'\n    encoding: gz+b64\n    content: {}\n",
            file.path,
            file.mode,
            file.content.as_str()
        );
    }
    text.push_str("runcmd:\n  - [sh, /root/anima-first-boot.sh]\n");
    Ok(text)
}

/// The same first boot as one script, for a server that takes no user data.
pub(super) fn script(programs: &Programs, code: &str) -> io::Result<Zeroizing<String>> {
    let mut text = Zeroizing::new("#!/bin/sh\nset -eu\numask 077\n".to_owned());
    for file in files(programs, code)? {
        let _ = write!(
            text,
            "echo {} | base64 -d | gzip -dc > {path}\nchmod {} {path}\n",
            file.content.as_str(),
            file.mode,
            path = file.path,
        );
    }
    text.push_str("exec sh /root/anima-first-boot.sh\n");
    Ok(text)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fleet::cloud_servers::releases::Hosting;

    /// The limit of AWS, before base64.
    const MOST_USER_DATA: usize = 16 * 1024;

    fn programs() -> Programs {
        Programs {
            version: "0.8.42".to_owned(),
            link_sha256: "a".repeat(64),
            daemon_sha256: "b".repeat(64),
            hosting: Some(Hosting {
                applications_sha256: "c".repeat(64),
                settings_sha256: "d".repeat(64),
            }),
        }
    }

    #[test]
    fn the_packaged_install_script_is_the_one_of_the_release() {
        assert!(
            INSTALL_SCRIPT == include_str!("../../../../../deploy/bin/anima-install"),
            "copy deploy/bin/anima-install to crates/hub/src/fleet/cloud_servers/anima-install.sh"
        );
    }

    fn first_boot(programs: &Programs) -> String {
        use std::io::Read as _;
        let [_, _, first_boot] = files(programs, "anima-install.1.secret").unwrap();
        let bytes = STANDARD.decode(first_boot.content.as_str()).unwrap();
        let mut text = String::new();
        flate2::read::GzDecoder::new(&*bytes)
            .read_to_string(&mut text)
            .unwrap();
        text
    }

    #[test]
    fn the_first_boot_names_the_hosting_programs_only_of_a_release_that_has_them() {
        let options = format!(
            "--daemon-sha256 {} --applications-sha256 {} --hosting-settings-sha256 {} --no-hosting --enable-linger \\\n",
            "b".repeat(64),
            "c".repeat(64),
            "d".repeat(64)
        );
        let text = first_boot(&programs());
        assert!(text.contains(&options));
        let host = "\nsh /usr/local/lib/anima-install.sh --host-for anima --daemon-sha256 bbbb";
        assert!(text.find(host) > text.find("< /root/anima-install-code"));
        assert!(text.contains(" \\\n    || echo '"), "{text}");
        let before = Programs {
            hosting: None,
            ..programs()
        };
        let options = format!("--daemon-sha256 {} --enable-linger \\\n", "b".repeat(64));
        assert!(first_boot(&before).contains(&options));
        assert!(!first_boot(&before).contains("--host-for"));
    }

    #[test]
    fn cvm_027_the_user_data_fits_at_each_provider() {
        let code: String = (0..600_u32)
            .map(|n| char::from(b'a' + u8::try_from(n * n % 26).unwrap()))
            .collect();
        assert!(user_data(&programs(), &code).unwrap().len() < MOST_USER_DATA);
    }

    #[test]
    #[cfg(unix)]
    fn cvm_027_both_forms_write_the_same_files_and_the_code_only_for_root() {
        let form = user_data(&programs(), "anima-install.1.secret").unwrap();
        let script = script(&programs(), "anima-install.1.secret").unwrap();
        for file in files(&programs(), "anima-install.1.secret").unwrap() {
            assert!(form.contains(file.content.as_str()), "{}", file.path);
            assert!(script.contains(file.content.as_str()), "{}", file.path);
        }
        let folder = tempfile::tempdir().unwrap();
        let root = folder.path().display().to_string();
        let local = script
            .replace("/usr/local/lib/", &format!("{root}/"))
            .replace("/root/", &format!("{root}/"))
            .replace("exec sh", "test -f");
        let run = std::process::Command::new("sh")
            .args(["-c", &local])
            .status()
            .unwrap();
        assert!(run.success());
        let code = folder.path().join("anima-install-code");
        assert_eq!(
            std::fs::read_to_string(&code).unwrap(),
            "anima-install.1.secret\n"
        );
        let mode = std::os::unix::fs::PermissionsExt::mode(
            &std::fs::metadata(&code).unwrap().permissions(),
        );
        assert_eq!(mode & 0o777, 0o600);
        assert_eq!(
            std::fs::read_to_string(folder.path().join("anima-install.sh")).unwrap(),
            INSTALL_SCRIPT
        );
    }
}
