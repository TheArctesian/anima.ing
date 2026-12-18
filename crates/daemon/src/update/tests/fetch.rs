//! The daemon's decision on an instruction of the hub (K8 Section 8.2), and what it reports
//! (K8 Section 8.1).

use daemon_core::wire::{Switch, TryCause, TryResult, UpdateInstruction};

use super::{Bench, version};
use crate::update::fetch::{Facts, decide};
use crate::update::ledger::{Outcome, RESULT_FILE};
use crate::update::report::{self, Busy, REFUSED_FILE};

const NOW: i64 = 1_800_000_000;

fn facts() -> Facts {
    Facts {
        own: version("0.2.0"),
        off: false,
        busy: false,
        working: false,
        asked: None,
        last: None,
        now: NOW,
    }
}

fn told(text: &str, again: bool) -> UpdateInstruction {
    UpdateInstruction {
        version: text.to_owned(),
        again,
    }
}

#[test]
fn rol_009_a_higher_version_is_asked_for_with_its_again() {
    let request = decide(&told("0.3.0", true), facts()).unwrap();
    assert_eq!((request.version, request.again), (version("0.3.0"), true));
    assert_eq!(request.id, 1_800_000_000_000);
}

#[test]
fn rol_028_k8_8_2_the_daemon_does_nothing_when_it_must_not_start() {
    let cases = [
        (told("0.2.0", false), facts(), "its own version"),
        (
            told("v0.3", false),
            facts(),
            "a version that breaks the rule",
        ),
        (
            told("0.3.0", false),
            Facts {
                off: true,
                ..facts()
            },
            "set off at the machine",
        ),
        (
            told("0.3.0", false),
            Facts {
                busy: true,
                ..facts()
            },
            "busy",
        ),
        (
            told("0.3.0", false),
            Facts {
                working: true,
                ..facts()
            },
            "a replacement runs",
        ),
        (
            told("0.3.0", false),
            Facts {
                asked: Some((version("0.3.0"), NOW - 60)),
                ..facts()
            },
            "asked a minute ago, no result yet",
        ),
    ];
    for (instruction, facts, case) in cases {
        assert_eq!(decide(&instruction, facts), None, "{case}");
    }
}

#[test]
fn rol_032_a_spent_version_waits_for_try_again() {
    let rolled = Outcome::ended(
        NOW - 30,
        version("0.3.0"),
        (TryResult::RolledBack, TryCause::NoCheck),
        2,
    );
    let spent = Facts {
        last: Some(rolled),
        ..facts()
    };
    assert_eq!(decide(&told("0.3.0", false), spent), None);
    assert!(decide(&told("0.3.0", true), spent).is_some(), "Try again");
    let once = Outcome::ended(
        NOW - 30,
        version("0.3.0"),
        (TryResult::RolledBack, TryCause::NoCheck),
        1,
    );
    let asked = Facts {
        last: Some(once),
        asked: Some((version("0.3.0"), NOW - 300)),
        ..facts()
    };
    assert!(
        decide(&told("0.3.0", false), asked).is_some(),
        "the second try after the first result"
    );
    let refused = Outcome::ended(
        NOW,
        version("0.3.0"),
        (TryResult::Refused, TryCause::FileMismatch),
        1,
    );
    assert_eq!(
        decide(
            &told("0.3.0", false),
            Facts {
                last: Some(refused),
                ..facts()
            }
        ),
        None
    );
}

#[test]
fn k8_8_1_the_member_reports_the_previous_version_the_switch_and_the_newest_result() {
    let bench = Bench::new("0.2.0");
    let member = report::member(&bench.layout, release_record::Target::LinuxX8664, false);
    assert_eq!(
        (
            member.target.as_str(),
            member.switch,
            member.previous,
            member.last
        ),
        ("linux-x86_64", Switch::On, None, None)
    );
    std::fs::write(
        bench.layout.own.join("installed.json"),
        br#"{"version":"0.3.0","previous":"0.2.0"}"#,
    )
    .unwrap();
    let installed = Outcome::installed(NOW, version("0.3.0"), 1);
    std::fs::write(
        bench.layout.own.join(RESULT_FILE),
        serde_json::to_vec(&installed).unwrap(),
    )
    .unwrap();
    let older = Outcome::ended(
        NOW - 1,
        version("0.4.0"),
        (TryResult::Refused, TryCause::FetchFailed),
        1,
    );
    std::fs::write(
        bench.layout.inbox.join(REFUSED_FILE),
        serde_json::to_vec(&older).unwrap(),
    )
    .unwrap();
    std::fs::write(bench.layout.off(), b"").unwrap();
    let member = report::member(&bench.layout, release_record::Target::LinuxX8664, true);
    assert_eq!(member.switch, Switch::Off);
    assert_eq!(member.previous.as_deref(), Some("0.2.0"));
    assert!(member.busy);
    let last = member.last.unwrap();
    assert_eq!(
        (last.version.as_str(), last.result),
        ("0.3.0", TryResult::Installed),
        "the newer result wins"
    );
    let json = serde_json::to_value(report::member(
        &bench.layout,
        release_record::Target::LinuxX8664,
        false,
    ))
    .unwrap();
    assert_eq!(
        json["last"],
        serde_json::json!({"version": "0.3.0", "result": "installed", "tries": 1})
    );
}

#[test]
fn rol_028_a_job_makes_the_machine_busy_while_it_runs() {
    assert!(!report::is_busy());
    let job = Busy::hold();
    assert!(report::is_busy());
    drop(job);
    assert!(!report::is_busy());
}

#[test]
fn rol_029_the_mark_names_the_version_and_the_start_and_refuses_another_invocation_form() {
    let bench = Bench::new("0.2.0");
    let invocation = "0123456789abcdef0123456789abcdef";
    report::mark_checked(&bench.layout, version("0.3.0"), invocation).unwrap();
    let written = std::fs::read_to_string(bench.layout.check.join("good")).unwrap();
    assert_eq!(written, format!("0.3.0 {invocation}\n"));
    assert!(report::mark_checked(&bench.layout, version("0.3.0"), "").is_err());
}
