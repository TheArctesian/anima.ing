//! K8 Section 4, `osUpdate` (R-905; AOS-026, AOS-034, AOS-046).

use chrono::{DateTime, TimeDelta, Utc};
use proptest::prelude::*;
use uuid::Uuid;

use crate::wire::{
    Accepted, Batch, BatchOsUpdate, BootState, DaemonBuild, OsChannel, OsUpdateResult, RefusalCode,
    RestartHold, RestartReason, Updater,
};

const BATCH: &str = include_str!("../tests/k8/batch.json");

/// One change that puts device text where K8 takes a fixed form.
type Breach = fn(&mut BatchOsUpdate);

/// The example of Section 18.2 of the proposal, with the deadline 15 minutes after [`now`].
const EXAMPLE: &str = r#"{
  "release": "20261217033000", "staged": "20261218033000", "channel": "stable",
  "checkedAt": 1797478200, "boot": "current", "hubConfirmed": false,
  "last": { "version": "20261216033000", "result": "rolled_back", "at": 1797391800 },
  "unattended": { "enabled": true, "window": { "start": "03:00", "minutes": 120 }, "waitingOn": ["session", "job"] },
  "restart": { "reason": "update", "deadline": 1794132930 }
}"#;

fn now() -> DateTime<Utc> {
    "2026-11-08T10:00:30Z".parse().unwrap()
}

fn example() -> BatchOsUpdate {
    serde_json::from_str(EXAMPLE).unwrap()
}

fn batch(updater: Option<Updater>, report: BatchOsUpdate) -> Batch {
    let mut batch: Batch = serde_json::from_str(BATCH).unwrap();
    batch.daemon_build = updater.map(|updater| DaemonBuild {
        version_known: false,
        commit: None,
        architecture: "x86_64".to_owned(),
        updater,
    });
    batch.os_update = Some(report);
    batch
}

fn device() -> Uuid {
    "0192f5c4-6f1e-7a3b-9c2d-5e8f1a2b3c4d".parse().unwrap()
}

fn checked(report: BatchOsUpdate) -> Result<Accepted, RefusalCode> {
    batch(Some(Updater::AnimaOs), report).check(device(), now())
}

fn with(change: impl FnOnce(&mut BatchOsUpdate)) -> BatchOsUpdate {
    let mut report = example();
    change(&mut report);
    report
}

fn deadline_after(seconds: i64) -> i64 {
    (now() + TimeDelta::seconds(seconds)).timestamp()
}

#[test]
fn r_905_an_anima_os_daemon_hands_over_the_report() {
    let report = example();
    assert_eq!(report.boot, BootState::Current);
    assert_eq!(report.channel, Some(OsChannel::Stable));
    assert_eq!(
        report.restart.as_ref().unwrap().deadline,
        deadline_after(900)
    );
    let accepted = checked(report.clone()).unwrap();
    assert_eq!(accepted.os_update, Some(report.clone()));
    let written = serde_json::to_value(&report).unwrap();
    let expected: serde_json::Value = serde_json::from_str(EXAMPLE).unwrap();
    assert_eq!(written, expected, "the member keeps the K8 spelling");
    let bare = serde_json::from_str::<BatchOsUpdate>(r#"{"boot":"fallback"}"#).unwrap();
    assert!(checked(bare).is_ok(), "only boot is required");
}

#[test]
fn r_905_any_other_daemon_that_sends_the_member_is_malformed() {
    for updater in [
        None,
        Some(Updater::None),
        Some(Updater::Unit),
        Some(Updater::Unknown),
    ] {
        assert_eq!(
            batch(updater, example()).check(device(), now()).err(),
            Some(RefusalCode::Malformed),
            "{updater:?}"
        );
    }
}

#[test]
fn aos_046_a_restart_notice_is_at_most_30_minutes_ahead() {
    let notice = |seconds| {
        with(|report| report.restart.as_mut().unwrap().deadline = deadline_after(seconds))
    };
    assert!(checked(notice(1800)).is_ok(), "exactly 30 minutes is taken");
    assert!(
        checked(notice(-3600)).is_ok(),
        "a deadline that has passed is kept"
    );
    assert_eq!(checked(notice(1801)).err(), Some(RefusalCode::Malformed));
    assert_eq!(
        checked(notice(86_400 * 365)).err(),
        Some(RefusalCode::Malformed)
    );
    assert_eq!(
        checked(with(|report| report.restart.as_mut().unwrap().deadline = -1)).err(),
        Some(RefusalCode::Malformed)
    );
}

#[test]
fn r_905_a_code_the_hub_does_not_know_reads_as_its_fixed_value() {
    let text = EXAMPLE
        .replace(r#""result": "rolled_back""#, r#""result": "exploded""#)
        .replace(r#""boot": "current""#, r#""boot": "half""#)
        .replace(r#""channel": "stable""#, r#""channel": "canary""#)
        .replace(
            r#"["session", "job"]"#,
            r#"["session", "printer", "job", "fax"]"#,
        )
        .replace(r#""reason": "update""#, r#""reason": "maintenance""#);
    let report: BatchOsUpdate = serde_json::from_str(&text).unwrap();
    let accepted = checked(report).unwrap().os_update.unwrap();
    assert_eq!(accepted.last.unwrap().result, OsUpdateResult::Failed);
    assert_eq!(
        accepted.boot,
        BootState::Unknown,
        "unknown is never healthy"
    );
    assert_eq!(accepted.channel, None);
    assert_eq!(
        accepted.unattended.unwrap().waiting_on.unwrap(),
        [RestartHold::Session, RestartHold::Other, RestartHold::Job],
        "kinds only, each once"
    );
    assert_eq!(accepted.restart.unwrap().reason, RestartReason::Planned);
    let planned = EXAMPLE.replace(r#""reason": "update""#, r#""reason": "planned""#);
    let report: BatchOsUpdate = serde_json::from_str(&planned).unwrap();
    assert_eq!(report.restart.unwrap().reason, RestartReason::Planned);
}

#[test]
fn r_905_device_text_in_a_fixed_field_is_malformed() {
    let cases: [(&str, Breach); 7] = [
        ("a release with a job name", |r| {
            r.release = Some("backup of /home".into());
        }),
        ("a release of 13 digits", |r| {
            r.release = Some("2026121703300".into());
        }),
        ("a staged release with a path", |r| {
            r.staged = Some("/nix/store/abc".into());
        }),
        ("a last version with letters", |r| {
            r.last.as_mut().unwrap().version = "2026121603300x".into();
        }),
        ("a window start with text", |r| {
            r.unattended
                .as_mut()
                .unwrap()
                .window
                .as_mut()
                .unwrap()
                .start = "03:00 job".into();
        }),
        ("a window of no minutes", |r| {
            r.unattended
                .as_mut()
                .unwrap()
                .window
                .as_mut()
                .unwrap()
                .minutes = 0;
        }),
        ("a check before 1970", |r| r.checked_at = Some(-5)),
    ];
    for (case, change) in cases {
        assert_eq!(
            checked(with(change)).err(),
            Some(RefusalCode::Malformed),
            "{case}"
        );
    }
    let names =
        r#"{"boot":"current","unattended":{"enabled":true,"waitingOn":["container nextcloud"]}}"#;
    let report: BatchOsUpdate = serde_json::from_str(names).unwrap();
    assert_eq!(
        report.unattended.unwrap().waiting_on.unwrap(),
        [RestartHold::Other],
        "a name is never kept: it reads as a kind"
    );
}

proptest! {
    /// The fixed forms hold for any text: a release is 14 digits and a window start is a clock.
    #[test]
    fn r_905_only_fixed_forms_pass(text in ".{0,24}", minutes in 0_u16..2000) {
        let release = text.len() == 14 && text.bytes().all(|byte| byte.is_ascii_digit());
        let report = with(|report| report.release = Some(text.clone()));
        prop_assert_eq!(report.fits(now()), release);
        let clock = text.len() == 5
            && text.as_bytes()[2] == b':'
            && text[..2].parse::<u8>().is_ok_and(|hours| hours < 24 && text[..2].bytes().all(|b| b.is_ascii_digit()))
            && text[3..].parse::<u8>().is_ok_and(|mins| mins < 60 && text[3..].bytes().all(|b| b.is_ascii_digit()));
        let report = with(|report| {
            let window = report.unattended.as_mut().unwrap().window.as_mut().unwrap();
            window.start = text.clone();
            window.minutes = minutes;
        });
        prop_assert_eq!(report.fits(now()), clock && (1..=1440).contains(&minutes));
    }

    /// Any word in a code field parses to one of the fixed codes: no device text is kept.
    #[test]
    fn r_905_any_word_in_a_code_reads_as_a_fixed_code(
        result in "[a-z_ ]{0,12}", hold in "[a-z _]{0,16}", boot in "[a-z ]{0,10}"
    ) {
        let text = format!(
            r#"{{"boot":{boot:?},"last":{{"version":"20261216033000","result":{result:?},"at":1}},"unattended":{{"enabled":false,"waitingOn":[{hold:?}]}}}}"#
        );
        let report: BatchOsUpdate = serde_json::from_str(&text).unwrap();
        let written = serde_json::to_value(&report).unwrap();
        let codes = |value: &serde_json::Value, known: &[&str]| {
            value.as_str().is_some_and(|code| known.contains(&code))
        };
        prop_assert!(codes(&written["boot"], &["current", "fallback", "unknown"]));
        prop_assert!(codes(
            &written["last"]["result"],
            &["current", "rolled_back", "refused", "held", "failed"]
        ));
        prop_assert!(codes(
            &written["unattended"]["waitingOn"][0],
            &["job", "agent", "build", "upload", "container", "session", "reservation", "window", "other"]
        ));
    }
}
