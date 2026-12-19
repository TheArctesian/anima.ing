//! Which installation a machine has, from its unit texts (ROL-044, U29 detection).

use std::path::{Path, PathBuf};

use proptest::prelude::*;

use super::legacy_unit;
use crate::bootstrap::layout::Paths;
use crate::bootstrap::legacy::{Found, Refusal, UnitFacts, classify, dropped, read_unit, words};

fn paths() -> Paths {
    Paths::system()
}

fn found(text: &str, update_units: bool) -> Found {
    classify(Some(&read_unit(text)), &paths(), update_units, &[])
}

#[test]
fn u28_rol_044_the_unit_of_install_system_is_a_legacy_install_of_its_program() {
    let unit = legacy_unit(&paths(), "/usr/local/bin/anima-daemon");
    assert_eq!(
        found(&unit, false),
        Found::Legacy {
            program: PathBuf::from("/usr/local/bin/anima-daemon")
        }
    );
    // Update units that someone left do not make a legacy program updatable.
    assert!(matches!(found(&unit, true), Found::Legacy { .. }));
}

#[test]
fn u28_the_layout_of_the_second_unit_is_bootstrapped_only_with_both_update_units() {
    let unit = legacy_unit(&paths(), "/usr/local/lib/anima-daemon/anima-daemon");
    assert_eq!(found(&unit, true), Found::Bootstrapped);
    assert_eq!(found(&unit, false), Found::Partial);
}

#[test]
fn u28_a_unit_that_this_cannot_read_plainly_is_refused() {
    let base = legacy_unit(&paths(), "/usr/local/bin/anima-daemon");
    let cases = [
        (
            base.replace(" run\n", " run --hosted-hub /x\n"),
            Refusal::ExecStart,
        ),
        (
            base.replace("ExecStart=/", "ExecStart=-/"),
            Refusal::ExecStart,
        ),
        (
            base.replace("ExecStart=/usr/local/bin/", "ExecStart=bin/"),
            Refusal::ExecStart,
        ),
        (
            base.replace("ExecStart=/usr", "ExecStart=\"/usr"),
            Refusal::ExecStart,
        ),
        (
            base.replace("User=anima-daemon", "User=root"),
            Refusal::Account,
        ),
        (
            base.replace(
                "ANIMA_DAEMON_HOME=/var/lib/anima-daemon",
                "ANIMA_DAEMON_HOME=/srv/d",
            ),
            Refusal::Home(PathBuf::from("/var/lib/anima-daemon")),
        ),
        (
            base.replace("Environment=ANIMA_DAEMON_HOME=/var/lib/anima-daemon\n", ""),
            Refusal::Home(PathBuf::from("/var/lib/anima-daemon")),
        ),
    ];
    for (text, refusal) in cases {
        assert_eq!(found(&text, false), Found::Refused(refusal), "{text}");
    }
}

#[test]
fn u28_a_drop_in_file_wins_over_the_unit_as_in_systemd_and_one_that_reaches_the_new_unit_is_refused()
 {
    let unit = read_unit(&legacy_unit(&paths(), "/usr/local/bin/anima-daemon"));
    let refused = |directive| {
        Found::Refused(Refusal::DropIn {
            file: paths().drop_ins(),
            directive,
        })
    };
    // The merge follows systemd: an empty ExecStart= drops the list of the unit before.
    let merged = unit.clone().with(read_unit(
        "[Service]\nExecStart=\nExecStart=/opt/other run\n",
    ));
    assert_eq!(merged.exec, Some(vec!["/opt/other run".to_owned()]));
    // A drop-in file stays when the unit is replaced, so each that sets the command, the account
    // or the environment of the daemon is refused (S5 of the U28 review).
    for (text, directive) in [
        (
            "[Service]\nExecStart=\nExecStart=/opt/other run\n",
            "ExecStart",
        ),
        ("[Service]\nExecStart=/opt/second run\n", "ExecStart"),
        ("[Service]\nUser=root\n", "User"),
        ("[Service]\nGroup=root\n", "Group"),
        ("[Service]\nDynamicUser=yes\n", "DynamicUser"),
        ("[Service]\nEnvironment=\n", "Environment"),
        (
            "[Service]\nUnsetEnvironment=ANIMA_DAEMON_HOME\n",
            "UnsetEnvironment",
        ),
        (
            "[Service]\nEnvironmentFile=-/etc/default/anima\n",
            "EnvironmentFile",
        ),
    ] {
        let facts = unit.clone().with(read_unit(text));
        assert_eq!(
            classify(Some(&facts), &paths(), false, &[]),
            refused(directive),
            "{text}"
        );
    }
    // A drop-in file that only adds a variable, or a limit, changes neither.
    for text in [
        "[Service]\nEnvironment=HTTPS_PROXY=http://proxy:3128\n",
        "[Service]\nMemoryMax=1G\n",
    ] {
        let facts = unit.clone().with(read_unit(text));
        assert!(
            matches!(
                classify(Some(&facts), &paths(), false, &[]),
                Found::Legacy { .. }
            ),
            "{text}"
        );
    }
    // A line outside [Service] is not a fact of the service.
    let other = read_unit("[Unit]\nUser=anima-daemon\n");
    assert_eq!(other, UnitFacts::default());
}

#[test]
fn u28_no_system_unit_names_a_user_unit_when_there_is_one() {
    let user = PathBuf::from("/home/ada/.config/systemd/user/anima-daemon.service");
    assert_eq!(
        classify(None, &paths(), false, std::slice::from_ref(&user)),
        Found::Refused(Refusal::UserUnit(user))
    );
    assert!(matches!(
        classify(None, &paths(), false, &[]),
        Found::Refused(Refusal::NoDaemon(_))
    ));
}

#[test]
fn u28_words_follow_quotes_and_refuse_backslashes() {
    assert_eq!(words("a \"b c\" 'd'").unwrap(), ["a", "b c", "d"]);
    assert_eq!(words("A=\"x y\" B=z").unwrap(), ["A=x y", "B=z"]);
    assert_eq!(words("a\\ b"), None);
    assert_eq!(words("\"open"), None);
    let facts = read_unit("[Service]\nEnvironment=\"PATH=/bin\" ANIMA_DAEMON_HOME=/var/lib/x\n");
    assert_eq!(facts.home.as_deref(), Some("/var/lib/x"));
    let continued = read_unit("[Service]\nExecStart=/usr/bin/anima-daemon \\\n  run\n");
    assert_eq!(continued.exec.unwrap().len(), 1);
}

#[test]
fn u28_log_007_the_dropped_lines_are_named_by_their_key_only() {
    let new = legacy_unit(&paths(), "/usr/local/lib/anima-daemon/anima-daemon");
    let legacy = legacy_unit(&paths(), "/usr/local/bin/anima-daemon").replace(
        "[Service]\n",
        "[Service]\nEnvironment=SECRET_HUB_PASS=hunter2\nIPAddressAllow=192.0.2.0/24\n",
    );
    let names = dropped(&legacy, &new);
    assert_eq!(names, ["Environment", "IPAddressAllow"]);
    assert!(names.iter().all(|name| !name.contains("hunter2")));
    assert_eq!(dropped(&new, &new), Vec::<String>::new());
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(2000))]

    /// A unit text from anywhere never panics the reader, and a refusal is the only answer to a
    /// text that does not name exactly one plain command.
    #[test]
    fn u28_any_unit_text_reads_without_a_panic(text in "(\\PC|\n|\\\\|\"|'|=|\\[Service\\]){0,400}") {
        let facts = read_unit(&text);
        let found = classify(Some(&facts), &paths(), true, &[]);
        if let Found::Legacy { program } = found {
            prop_assert!(Path::new(&program).is_absolute());
        }
        let _ = dropped(&text, &text);
    }
}
