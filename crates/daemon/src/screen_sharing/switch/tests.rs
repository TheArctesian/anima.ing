use std::os::unix::fs::PermissionsExt as _;
use std::path::{Path, PathBuf};

use super::places::{Places, open_ports, packaged, state_line, unit_text};
use super::steps::copy_bundle;

fn places(home: &Path) -> Places {
    let home = home.to_string_lossy().into_owned();
    Places::of_this_user(move |name| (name == "HOME").then(|| home.clone())).unwrap()
}

fn bundle_at(root: &Path) -> PathBuf {
    std::fs::create_dir_all(root.join("bin")).unwrap();
    std::fs::write(root.join("bin/wayvnc"), b"#!/bin/sh\n").unwrap();
    root.to_path_buf()
}

#[test]
fn the_folders_follow_xdg_and_fall_back_to_home() {
    let found = Places::of_this_user(|name| match name {
        "HOME" => Some("/home/ada".into()),
        "XDG_DATA_HOME" => Some("/data".into()),
        "XDG_CONFIG_HOME" => Some("relative".into()),
        _ => None,
    })
    .unwrap();
    assert_eq!(found.wayvnc(), Path::new("/data/anima/wayvnc/bin/wayvnc"));
    assert_eq!(
        found.unit_file(),
        Path::new("/home/ada/.config/systemd/user/anima-screen-sharing.service"),
        "a relative XDG folder is ignored"
    );
    assert!(Places::of_this_user(|_| None).is_none());
}

#[test]
fn a_given_bundle_comes_first_and_the_earlier_copy_last() {
    let home = tempfile::tempdir().unwrap();
    let places = places(home.path());
    let daemon = home.path().join("pkg/bin/anima-daemon");
    assert_eq!(places.bundle_source(None, None, &daemon), None);

    let copy = bundle_at(&places.bundle());
    assert_eq!(places.bundle_source(None, None, &daemon), Some(copy));

    let beside = bundle_at(&home.path().join("pkg/libexec/anima/wayvnc"));
    assert_eq!(places.bundle_source(None, None, &daemon), Some(beside));

    let appdir = home.path().join("mount");
    let mounted = bundle_at(&appdir.join("usr/libexec/anima/wayvnc"));
    let appdir = appdir.to_string_lossy().into_owned();
    assert_eq!(
        places.bundle_source(None, Some(&appdir), &daemon),
        Some(mounted)
    );

    let given = bundle_at(&home.path().join("given"));
    assert_eq!(
        places.bundle_source(Some(&given), Some(&appdir), &daemon),
        Some(given)
    );
}

#[test]
fn a_daemon_inside_the_mounted_package_is_refused() {
    let daemon = Path::new("/tmp/.mount_anima-x/usr/bin/anima-daemon");
    assert!(packaged(daemon, Some("/tmp/.mount_anima-x")));
    assert!(!packaged(daemon, Some("")));
    assert!(!packaged(
        Path::new("/home/ada/.local/bin/anima-daemon"),
        Some("/tmp/.mount_anima-x")
    ));
    assert!(!packaged(daemon, None));
}

#[test]
fn the_unit_runs_the_host_of_this_daemon_and_waits_for_ready() {
    let text = unit_text(Path::new("/home/ada/.local/bin/anima-daemon"));
    assert!(
        text.contains("ExecStart=/home/ada/.local/bin/anima-daemon screen-sharing-host --unit\n")
    );
    assert!(text.contains("Type=notify\n"));
    assert!(text.contains("Restart=on-failure\n"));
    assert!(text.contains("WantedBy=graphical-session.target\n"));
}

#[test]
fn the_state_line_names_the_part_that_is_missing() {
    assert_eq!(state_line(true, true), "on");
    assert_eq!(state_line(false, false), "off");
    assert!(state_line(true, false).contains("closed"));
    assert!(state_line(false, true).contains("stopped"));
}

#[test]
fn the_open_ports_read_from_the_link() {
    assert_eq!(open_ports(br#"{"open":[22,5900]}"#), Some(vec![22, 5900]));
    assert_eq!(open_ports(b"not json"), None);
}

#[test]
fn the_copy_leaves_out_the_sources_and_any_group_write() {
    let root = tempfile::tempdir().unwrap();
    let source = bundle_at(&root.path().join("package"));
    std::fs::create_dir_all(source.join("sources/wayvnc")).unwrap();
    std::fs::create_dir_all(source.join("lib")).unwrap();
    std::fs::write(source.join("lib/libaml.so.1.0"), b"lib").unwrap();
    std::os::unix::fs::symlink("libaml.so.1.0", source.join("lib/libaml.so.1")).unwrap();
    std::fs::set_permissions(
        source.join("bin/wayvnc"),
        std::fs::Permissions::from_mode(0o777),
    )
    .unwrap();
    let destination = root.path().join("copy");
    std::fs::create_dir_all(destination.join("stale")).unwrap();

    copy_bundle(&source, &destination).unwrap();

    let mode = |path: &Path| std::fs::metadata(path).unwrap().permissions().mode() & 0o777;
    assert_eq!(mode(&destination.join("bin/wayvnc")), 0o755);
    assert_eq!(mode(&destination), 0o755);
    assert!(!destination.join("sources").exists());
    assert!(
        !destination.join("stale").exists(),
        "the old copy is replaced whole"
    );
    assert_eq!(
        std::fs::read_link(destination.join("lib/libaml.so.1")).unwrap(),
        Path::new("libaml.so.1.0")
    );
}

#[test]
fn lvs_w4_the_command_takes_on_off_or_state() {
    use super::Turn;
    let words = |line: &str| {
        line.split_whitespace()
            .map(str::to_owned)
            .collect::<Vec<_>>()
    };
    for (line, expected) in [
        ("on", Turn::On { bundle: None }),
        (
            "on --bundle /opt/anima/wayvnc",
            Turn::On {
                bundle: Some("/opt/anima/wayvnc".into()),
            },
        ),
        ("off", Turn::Off),
        ("state", Turn::State),
    ] {
        assert_eq!(
            Turn::parse(words(line).into_iter()),
            Some(expected),
            "{line}"
        );
    }
    for line in [
        "",
        "on --bundle relative",
        "on --bundle",
        "off now",
        "on --bundle /a /b",
    ] {
        assert_eq!(Turn::parse(words(line).into_iter()), None, "{line}");
    }
}
