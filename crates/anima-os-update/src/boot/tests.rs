use super::{loader, needs_blessing, release_version, release_version_text};

#[test]
fn the_boot_menu_waits_one_second_and_cannot_be_edited() {
    assert_eq!(
        loader("anima-*.conf"),
        "default anima-*.conf\ntimeout 1\neditor no\n"
    );
}

#[test]
fn only_a_counted_boot_that_is_not_yet_good_is_blessed() {
    assert!(needs_blessing("indeterminate\n"));
    for status in ["good\n", "bad\n", "clean\n", ""] {
        assert!(!needs_blessing(status), "{status}");
    }
}

#[test]
fn an_installed_release_version_is_exactly_fourteen_digits() {
    assert_eq!(
        release_version_text("20261121000000\n"),
        Some("20261121000000")
    );
    for text in [
        "2026112100000",
        "202611210000000",
        "2026112100000a",
        " 20261121000000",
        "",
    ] {
        assert_eq!(release_version_text(text), None, "{text}");
    }
}

#[test]
fn a_system_without_a_release_version_has_none_and_a_broken_one_is_refused() {
    let system = tempfile::tempdir().unwrap();
    let path = system.path().to_str().unwrap();
    assert_eq!(release_version(path).unwrap(), None);
    std::fs::create_dir(system.path().join("etc")).unwrap();
    std::fs::write(system.path().join("etc/anima-release-version"), "x").unwrap();
    assert!(release_version(path).is_err());
    std::fs::write(
        system.path().join("etc/anima-release-version"),
        "20261121000000\n",
    )
    .unwrap();
    assert_eq!(
        release_version(path).unwrap().as_deref(),
        Some("20261121000000")
    );
}
