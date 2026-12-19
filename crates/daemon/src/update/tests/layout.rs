//! Whether a machine has the second unit (the `updater` of K8 Section 4), the key in the program,
//! and the unit files that the daemon ships.

use std::path::Path;

use crate::update::layout::{
    Installation, Layout, UPDATE_PATH_FILE, UPDATE_UNIT_FILE, second_unit,
};
use crate::update::verify::{NIGHTLY_KEY, ReleaseKeys, STABLE_KEY};

fn with_units(path: &Path) -> bool {
    path.ends_with(UPDATE_UNIT_FILE) || path.ends_with(UPDATE_PATH_FILE)
}

#[test]
fn rol_015_u29_a_system_daemon_in_the_program_folder_with_both_units_has_the_second_unit() {
    let layout = Layout::system();
    let program = layout.current();
    let found = Installation {
        program: Some(&program),
        home: Path::new("/var/lib/anima-daemon"),
    };
    assert!(second_unit(&layout, &found, with_units));
}

#[test]
fn rol_044_u29_each_other_installation_has_no_second_unit() {
    let layout = Layout::system();
    let program = layout.current();
    let system = Path::new("/var/lib/anima-daemon");
    let legacy = Path::new("/usr/local/bin/anima-daemon");
    let cases = [
        (
            Some(legacy),
            system,
            "the program of a daemon from before U28",
        ),
        (
            Some(program.as_path()),
            Path::new("/home/a/.local/state/anima-daemon"),
            "a user service",
        ),
        (None, system, "a program that cannot be read"),
    ];
    for (program, home, case) in cases {
        let found = Installation { program, home };
        assert!(!second_unit(&layout, &found, with_units), "{case}");
    }
    let found = Installation {
        program: Some(&program),
        home: system,
    };
    let only_service = |path: &Path| path.ends_with(UPDATE_UNIT_FILE);
    assert!(!second_unit(&layout, &found, only_service), "no path unit");
    assert!(!second_unit(&layout, &found, |_| false), "no unit file");
}

#[test]
fn rol_007_rol_010_the_key_in_the_program_is_the_updater_key_of_the_releases() {
    let config: serde_json::Value = serde_json::from_str(include_str!(
        "../../../../../apps/desktop/src-tauri/tauri.conf.json"
    ))
    .unwrap();
    assert_eq!(config["plugins"]["updater"]["pubkey"], STABLE_KEY);
    assert_ne!(NIGHTLY_KEY, STABLE_KEY, "the nightly has its own key");
    assert!(
        ReleaseKeys::built_in().is_some(),
        "the stable and the nightly key read"
    );
}

#[test]
fn rol_015_rol_030_the_shipped_units_hold_the_measured_settings() {
    let daemon = include_str!("../../../units/anima-daemon.system.unit");
    let update = include_str!("../../../units/anima-daemon-update.system.unit");
    let path = include_str!("../../../units/anima-daemon-update.system.path");
    for line in [
        "Restart=always",
        "StartLimitIntervalSec=0",
        "KillMode=process",
        "ProtectSystem=strict",
    ] {
        assert!(
            daemon.lines().any(|text| text == line),
            "the daemon unit: {line}"
        );
    }
    for line in [
        "ExecStart=/usr/local/lib/anima-daemon/anima-daemon.updater update",
        "Type=notify",
        "Before=anima-daemon.service",
        "PrivateNetwork=yes",
        "IPAddressDeny=any",
        "RestrictAddressFamilies=AF_UNIX",
        "ReadWritePaths=/usr/local/lib/anima-daemon",
        "StateDirectory=anima-daemon-update",
        "CapabilityBoundingSet=CAP_DAC_READ_SEARCH",
        "TemporaryFileSystem=/var/lib:ro",
        "BindPaths=/var/lib/anima-daemon-update",
        "BindReadOnlyPaths=-/var/lib/anima-daemon/update -/var/lib/anima-daemon/check",
        "ProtectSystem=strict",
        "ConditionPathExists=|/var/lib/anima-daemon-update/pending",
    ] {
        assert!(
            update.lines().any(|text| text == line),
            "the second unit: {line}"
        );
    }
    assert!(
        path.lines()
            .any(|text| text == "PathChanged=/var/lib/anima-daemon/update/request")
    );
    let layout = Layout::system();
    assert!(update.contains(&layout.updater().display().to_string()));
    assert!(update.contains(&layout.pending().display().to_string()));
}
