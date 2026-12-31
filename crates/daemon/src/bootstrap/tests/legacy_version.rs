//! The version of the legacy daemon (U11 final pass, B3; ROL-012): what the fetch process notes of
//! `<legacy program> --version`, how root reads it, and the refusal of a lower release.

use std::os::unix::fs::PermissionsExt as _;
use std::time::Duration;

use proptest::prelude::*;

use super::{NEW_PROGRAM, key, release_of, version};
use crate::bootstrap::release::fetched::note_legacy_version;
use crate::bootstrap::release::{
    LEGACY_VERSION_FILE, ReleaseError, ReleaseFolder, admits, legacy_version_of,
};
use crate::update::ReleaseKeys;

/// B3 (ROL-012): a release lower than the legacy daemon is refused; with an unknown legacy version
/// the rule of the version of this program stays.
#[test]
fn rol_012_b3_a_release_lower_than_the_legacy_daemon_is_refused() {
    let own = version("0.1.0");
    assert!(matches!(
        admits(version("0.12.3"), false, own, Some(version("0.12.5"))),
        Err(ReleaseError::LowerThanLegacy(legacy)) if legacy == version("0.12.5")
    ));
    assert!(admits(version("0.12.5"), false, own, Some(version("0.12.5"))).is_ok());
    assert!(admits(version("0.12.3"), false, own, None).is_ok());
    assert!(matches!(
        admits(version("0.0.9"), false, own, None),
        Err(ReleaseError::Lower)
    ));
    let root = tempfile::tempdir().unwrap();
    let secret = key();
    let public = release_of(root.path(), &secret, NEW_PROGRAM, version("0.12.3"));
    let folder = ReleaseFolder {
        folder: root.path().to_owned(),
        version: version("0.12.3"),
    };
    std::fs::write(
        root.path().join(LEGACY_VERSION_FILE),
        b"anima-daemon 0.12.5\n",
    )
    .unwrap();
    let legacy = folder.legacy_version();
    assert_eq!(legacy, Some(version("0.12.5")));
    let keys = ReleaseKeys::new(vec![public]);
    let target = release_record::Target::LinuxX8664;
    assert!(matches!(
        folder.verify(&keys, target, legacy),
        Err(ReleaseError::LowerThanLegacy(_))
    ));
    assert!(folder.verify(&keys, target, None).is_ok());
}

/// B3: the version is read only in the form that `anima-daemon --version` prints; each other text
/// is an unknown version.
#[test]
fn b3_the_legacy_version_is_read_strictly() {
    assert_eq!(
        legacy_version_of(b"anima-daemon 0.12.5\n"),
        Some(version("0.12.5"))
    );
    assert_eq!(
        legacy_version_of(b"anima-daemon 0.12.5"),
        Some(version("0.12.5"))
    );
    for printed in [
        &b"anima-daemon 0.12.05\n"[..],
        b"anima-daemon 0.12.5\n\n",
        b"anima-daemon 0.12.5 beta\n",
        b"anima-daemon v0.12.5\n",
        b"anima-agent 0.12.5\n",
        b" anima-daemon 0.12.5\n",
        b"anima-daemon 0.12\n",
        b"\xff\xfe",
        b"",
    ] {
        assert_eq!(legacy_version_of(printed), None, "{printed:?}");
    }
}

proptest! {
    /// B3: no output of the legacy program panics the parse, and a version comes only from the one
    /// form. In half of the cases one byte is changed.
    #[test]
    fn b3_a_version_is_read_only_from_the_one_form(
        prefix in prop::sample::select(vec!["anima-daemon ", " anima-daemon ", "anima-agent ", ""]),
        lead in prop::sample::select(vec!["", "0", "v"]),
        (major, minor, patch) in any::<(u16, u16, u16)>(),
        end in prop::sample::select(vec!["", "\n", "\n\n", " beta\n"]),
        change in proptest::option::of(any::<(prop::sample::Index, u8)>()),
    ) {
        let number = format!("{major}.{minor}.{patch}");
        let mut printed = format!("{prefix}{lead}{number}{end}").into_bytes();
        if let Some((at, byte)) = change {
            let at = at.index(printed.len());
            printed[at] = byte;
        } else {
            let whole = prefix == "anima-daemon " && lead.is_empty() && ["", "\n"].contains(&end);
            prop_assert_eq!(legacy_version_of(&printed), whole.then(|| version(&number)));
        }
        if let Some(found) = legacy_version_of(&printed) {
            let line = format!("anima-daemon {found}");
            let with_end = format!("{line}\n");
            prop_assert!(printed == line.as_bytes() || printed == with_end.as_bytes());
        }
    }
}

/// B3: the fetch process notes what the legacy program printed for `--version`, with no
/// environment but `PATH`; a program that fails, does not end in time or prints too much gives an
/// unknown version.
#[test]
fn rol_012_b3_the_fetch_process_notes_only_a_version_printed_in_time() {
    let root = tempfile::tempdir().unwrap();
    let noted = |name: &str, body: &str| {
        let folder = root.path().join(name);
        std::fs::create_dir(&folder).unwrap();
        let program = root.path().join(format!("{name}.sh"));
        std::fs::write(&program, format!("#!/bin/sh\n{body}\n")).unwrap();
        std::fs::set_permissions(&program, std::fs::Permissions::from_mode(0o755)).unwrap();
        let started = std::time::Instant::now();
        note_legacy_version(&program, &folder, Duration::from_millis(500));
        assert!(started.elapsed() < Duration::from_secs(5), "{name}");
        let release = ReleaseFolder {
            folder: folder.clone(),
            version: version("0.12.5"),
        };
        (
            release.legacy_version(),
            std::fs::read(folder.join(LEGACY_VERSION_FILE)).ok(),
        )
    };
    let plain = r#"[ "$1" = --version ] && [ -z "$HOME" ] && [ "$PATH" = /usr/sbin:/usr/bin ] && echo "anima-daemon 0.12.5""#;
    assert_eq!(noted("plain", plain).0, Some(version("0.12.5")));
    assert_eq!(
        noted("fails", "echo 'anima-daemon 0.12.5'; exit 1"),
        (None, None)
    );
    assert_eq!(
        noted("slow", "sleep 3; echo 'anima-daemon 0.12.5'"),
        (None, None)
    );
    let (long, kept) = noted("long", "echo 'anima-daemon 0.12.5'; head -c 1000 /dev/zero");
    assert_eq!(long, None);
    assert_eq!(
        kept.map(|bytes| bytes.len()),
        Some(64),
        "at most 64 bytes are kept"
    );
}
