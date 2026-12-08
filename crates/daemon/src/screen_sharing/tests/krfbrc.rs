use std::path::Path;

use super::super::krfb::{release, unit_text};
use super::super::krfbrc::{self, BACKUP, stored_password, with_password};
use super::super::obscure::obscure;

const OTHER_KEYS: &str = "[MainWindow]\nstartMinimized=true\n\n[Security]\nallowDesktopControl=true\ndesktopPassword=old\nnoWallet=false\n\n[TCP]\nport=5900\n";

#[test]
fn lvs_004_the_edit_keeps_each_other_key_and_sets_the_owned_ones_once() {
    let text = with_password(OTHER_KEYS, "abcd2345");
    assert_eq!(
        *text,
        format!(
            "[MainWindow]\nstartMinimized=true\n\n[Security]\nallowDesktopControl=true\ndesktopPassword={o}\nnoWallet=true\nallowUnattendedAccess=true\nunattendedPassword={o}\n\n[TCP]\nport=5900\n",
            o = *obscure("abcd2345")
        )
    );
    assert_eq!(
        stored_password(&text).as_deref().map(String::as_str),
        Some("abcd2345")
    );
    let again = with_password(&text, "efgh6789");
    assert_eq!(again.matches("desktopPassword=").count(), 1);
    assert_eq!(
        stored_password(&again).as_deref().map(String::as_str),
        Some("efgh6789")
    );
}

#[test]
fn lvs_004_a_file_with_no_security_group_gets_one() {
    for start in ["", "[TCP]\nport=5900\n"] {
        let text = with_password(start, "abcd2345");
        assert!(text.starts_with(start), "{text:?}");
        assert!(text.contains("[Security]\nnoWallet=true\nallowUnattendedAccess=true\n"));
        assert_eq!(
            stored_password(&text).as_deref().map(String::as_str),
            Some("abcd2345")
        );
    }
}

/// The plan's acceptance (LVS-T3): KDE's own reader gives back the obscured password. Runs only
/// where `kreadconfig5` is installed; its value is then put through KDE's obscure, as krfb does.
#[test]
fn lvs_004_kdes_reader_reads_the_written_password_back() {
    let Some(reader) = ["/usr/bin/kreadconfig5", "/usr/bin/kreadconfig6"]
        .into_iter()
        .map(Path::new)
        .find(|path| path.is_file())
    else {
        return;
    };
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("krfbrc");
    std::fs::write(&path, OTHER_KEYS).unwrap();
    krfbrc::replace(&path, &with_password(OTHER_KEYS, "Qx7Tz9kP")).unwrap();
    let read = |key: &str, group: &str| {
        let output = std::process::Command::new(reader)
            .env("XDG_CONFIG_HOME", dir.path())
            .args([
                "--file",
                path.to_str().unwrap(),
                "--group",
                group,
                "--key",
                key,
            ])
            .output()
            .unwrap();
        String::from_utf8(output.stdout)
            .unwrap()
            .trim_end_matches('\n')
            .to_owned()
    };
    assert_eq!(*obscure(&read("desktopPassword", "Security")), "Qx7Tz9kP");
    assert_eq!(
        *obscure(&read("unattendedPassword", "Security")),
        "Qx7Tz9kP"
    );
    assert_eq!(read("noWallet", "Security"), "true");
    assert_eq!(read("port", "TCP"), "5900");
    assert_eq!(
        std::fs::read_to_string(dir.path().join(BACKUP)).unwrap(),
        OTHER_KEYS
    );
}

#[test]
fn lvs_d1_the_release_reads_from_a_package_version() {
    assert_eq!(release("4:23.08.5-0ubuntu3"), Some((23, 8)));
    assert_eq!(release("24.02.1"), Some((24, 2)));
    assert_eq!(release("unknown"), None);
}

#[test]
fn lvs_d1_the_unit_names_the_patched_plugin_only_when_given() {
    let with = unit_text(
        Path::new("/usr/bin/krfb"),
        Some(Path::new("/home/u/.local/lib/krfb-qtplugins")),
    );
    assert!(with.contains("Environment=QT_PLUGIN_PATH=/home/u/.local/lib/krfb-qtplugins\n"));
    assert!(with.contains("ExecStart=/usr/bin/krfb --nodialog\n"));
    assert!(!unit_text(Path::new("/usr/bin/krfb"), None).contains("QT_PLUGIN_PATH"));
}
