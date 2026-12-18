use proptest::prelude::*;

use super::*;
use crate::wire::{DaemonBuild, Updater};

fn with_version(version: &str) -> impl FnOnce(&mut Batch) {
    let version = version.to_owned();
    move |batch: &mut Batch| batch.daemon_version = Some(version)
}

#[test]
fn r_122_a_batch_without_a_version_is_taken_with_none() {
    assert!(
        !BATCH.contains("daemonVersion"),
        "the K8 example is an older daemon's"
    );
    assert_eq!(checked(|_| {}).unwrap().daemon_version, None);
}

#[test]
fn r_122_the_version_of_a_batch_reaches_the_hub_as_sent() {
    for version in ["0.1.0", "12.0.3", "1.2.3-rc.1+build.5"] {
        let accepted = checked(with_version(version)).unwrap();
        assert_eq!(accepted.daemon_version.as_deref(), Some(version));
    }
    let longest = format!("1{}", ".0".repeat(31) + "0");
    assert_eq!(longest.len(), 64);
    assert_accepted("64 bytes", with_version(&longest));
}

#[test]
fn r_122_a_version_that_breaks_the_rule_is_malformed() {
    let too_long = format!("1{}", "0".repeat(64));
    let cases = [
        ("empty", ""),
        ("no leading digit", "v0.1.0"),
        ("a space", "0.1.0 beta"),
        ("a control character", "0.1.0\n"),
        ("a slash", "0.1.0/x"),
        ("not ASCII", "0.1.0é"),
        ("65 bytes", too_long.as_str()),
    ];
    for (case, version) in cases {
        assert_malformed(case, with_version(version));
    }
}

#[test]
fn r_122_the_daemon_signs_its_batch_with_its_version_in_camel_case() {
    let build = crate::wire::DaemonBuild::of(Some("0.3.1"), None, crate::wire::Updater::None);
    let batch =
        Batch::new(device(), [], Announcements::default()).from_daemon(build, Some("0.3.1"));
    let written = serde_json::to_value(&batch).unwrap();
    assert_eq!(written["daemonVersion"], "0.3.1");
    let unsigned =
        serde_json::to_value(Batch::new(device(), [], Announcements::default())).unwrap();
    assert!(
        unsigned.get("daemonVersion").is_none(),
        "no member when unsigned"
    );
}

const COMMIT: &str = "2f2b1b6490c3a1e5d7f8a9b0c1d2e3f4a5b6c7d8";

fn release() -> DaemonBuild {
    DaemonBuild {
        version_known: true,
        commit: Some(COMMIT.to_owned()),
        architecture: "x86_64".to_owned(),
        updater: Updater::Unit,
    }
}

fn with_build(build: DaemonBuild, version: Option<&'static str>) -> impl FnOnce(&mut Batch) {
    move |batch: &mut Batch| {
        batch.daemon_build = Some(build);
        batch.daemon_version = version.map(str::to_owned);
    }
}

#[test]
fn r_897_a_batch_without_a_build_is_taken_with_none() {
    assert!(
        !BATCH.contains("daemonBuild"),
        "the K8 example is an older daemon's"
    );
    assert_eq!(checked(|_| {}).unwrap().daemon_build, None);
}

#[test]
fn r_897_the_build_of_a_release_reaches_the_hub_as_sent() {
    let accepted = checked(with_build(release(), Some("0.8.26"))).unwrap();
    assert_eq!(accepted.daemon_build, Some(release()));
    assert_eq!(accepted.daemon_version.as_deref(), Some("0.8.26"));
}

#[test]
fn rol_051_a_build_with_no_release_version_sends_no_version_and_says_so() {
    let unknown = DaemonBuild {
        version_known: false,
        commit: None,
        ..release()
    };
    let accepted = checked(with_build(unknown.clone(), None)).unwrap();
    assert_eq!(accepted.daemon_version, None, "never 0.1.0 in its place");
    assert_eq!(accepted.daemon_build, Some(unknown.clone()));
    assert_malformed(
        "an unknown version with a version",
        with_build(unknown, Some("0.1.0")),
    );
    assert_malformed("a known version with none", with_build(release(), None));
}

#[test]
fn r_897_a_build_that_breaks_the_rule_is_malformed() {
    let commits = [
        ("short commit", "2f2b1b6"),
        (
            "upper-case commit",
            "2F2B1B6490C3A1E5D7F8A9B0C1D2E3F4A5B6C7D8",
        ),
        ("41 digits", "2f2b1b6490c3a1e5d7f8a9b0c1d2e3f4a5b6c7d8a"),
        (
            "not hexadecimal",
            "zf2b1b6490c3a1e5d7f8a9b0c1d2e3f4a5b6c7d8",
        ),
        ("empty commit", ""),
    ];
    for (case, commit) in commits {
        let build = DaemonBuild {
            commit: Some(commit.to_owned()),
            ..release()
        };
        assert_malformed(case, with_build(build, Some("0.8.26")));
    }
    let long = "a".repeat(33);
    let architectures = [
        ("empty architecture", ""),
        ("upper case", "X86_64"),
        ("a path", "../x86"),
        ("a space", "x86 64"),
        ("33 bytes", long.as_str()),
    ];
    for (case, architecture) in architectures {
        let build = DaemonBuild {
            architecture: architecture.to_owned(),
            ..release()
        };
        assert_malformed(case, with_build(build, Some("0.8.26")));
    }
}

#[test]
fn r_897_an_updater_that_the_hub_does_not_know_is_kept_as_none() {
    let text = format!(
        r#"{{"versionKnown":true,"architecture":"riscv64","updater":"image_slot","commit":"{COMMIT}"}}"#
    );
    let sent: DaemonBuild = serde_json::from_str(&text).unwrap();
    assert_eq!(sent.updater, Updater::Unknown);
    let accepted = checked(with_build(sent, Some("0.9.0"))).unwrap();
    let kept = accepted.daemon_build.unwrap();
    assert_eq!(kept.updater, Updater::None);
    assert_eq!(kept.architecture, "riscv64");
}

#[test]
fn r_897_the_member_is_camel_case_and_leaves_out_an_unknown_commit() {
    let build = DaemonBuild {
        commit: None,
        updater: Updater::AnimaOs,
        ..release()
    };
    let batch =
        Batch::new(device(), [], Announcements::default()).from_daemon(build, Some("0.8.26"));
    let written = serde_json::to_value(&batch).unwrap();
    assert_eq!(
        written["daemonBuild"],
        serde_json::json!({ "versionKnown": true, "architecture": "x86_64", "updater": "anima_os" })
    );
}

#[test]
fn aos_030_anima_os_wins_over_a_second_unit() {
    assert_eq!(Updater::of(Some("anima"), true), Updater::AnimaOs);
    assert_eq!(Updater::of(Some("anima"), false), Updater::AnimaOs);
    assert_eq!(Updater::of(Some("debian"), true), Updater::Unit);
    assert_eq!(Updater::of(Some("debian"), false), Updater::None);
    assert_eq!(Updater::of(None, false), Updater::None);
}

#[test]
fn r_897_each_known_updater_has_one_word_both_ways() {
    for updater in [Updater::Unit, Updater::None, Updater::AnimaOs] {
        assert_eq!(Updater::parse(updater.as_str()), Some(updater));
        let json = serde_json::to_value(updater).unwrap();
        assert_eq!(json, updater.as_str());
    }
    assert_eq!(Updater::Unknown.as_str(), "none");
    assert_eq!(Updater::parse("unknown"), None);
}

#[test]
fn rol_051_the_build_of_this_program_names_its_architecture() {
    let build = DaemonBuild::of(None, None, Updater::None);
    assert!(!build.version_known);
    assert_eq!(build.architecture, std::env::consts::ARCH);
    assert!(build.fits(None));
}

proptest! {
    /// Each text the device sends is held to the rule: the check never panics, and what it takes
    /// is only a commit of 40 hexadecimal digits and a short lower-case architecture.
    #[test]
    fn r_897_the_check_takes_only_the_forms_of_k8(
        commit in proptest::option::of(".{0,48}"),
        architecture in ".{0,40}",
        version_known in any::<bool>(),
    ) {
        let build = DaemonBuild { version_known, commit: commit.clone(), architecture: architecture.clone(), updater: Updater::None };
        let version = version_known.then_some("1.0.0");
        if let Ok(accepted) = checked(with_build(build, version)) {
            let kept = accepted.daemon_build.unwrap();
            prop_assert!(kept.commit.as_deref().is_none_or(|c| c.len() == 40
                && c.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))));
            prop_assert!((1..=32).contains(&kept.architecture.len()));
            prop_assert!(kept.architecture.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_'));
        }
    }
}
