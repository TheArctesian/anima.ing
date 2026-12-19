//! R-905: the member that the status of `anima-os-update` gives, and nothing that it does not.

use chrono::{DateTime, Utc};
use proptest::prelude::*;
use serde_json::{Value, json};

use super::report;
use crate::wire::{BootState, OsUpdateResult};

fn now() -> DateTime<Utc> {
    DateTime::from_timestamp(1_797_478_800, 0).unwrap()
}

/// A status as `remote-status` prints it on an image with a staged release.
fn staged() -> Value {
    json!({
        "phase": "staged", "version": "20261218033000", "highest": "20261218033000",
        "system": "/nix/store/abc-nixos-system", "previous": "/nix/store/def-nixos-system",
        "installedVersion": "20261217033000",
        "activationWindow": { "phase": "none" },
        "unattended": { "enabled": true, "policyError": null,
            "last": { "phase": "held", "reason": "previous-rollback",
                "version": "20261218033000", "at": 1_797_478_200 } },
        "restartDrain": { "operation": "activate", "waitingOn": ["build of anima-secret"] },
        "remote": { "jobs": {}, "result": null },
    })
}

/// R-905: each member comes from its own value of the status; no path, job name or reason of
/// the device reaches the member.
#[test]
fn r_905_the_status_gives_its_members_and_no_device_text() {
    let member = report(&staged(), now()).unwrap();
    assert_eq!(member.release.as_deref(), Some("20261217033000"));
    assert_eq!(member.staged.as_deref(), Some("20261218033000"));
    assert_eq!(member.boot, BootState::Current);
    let last = member.last.clone().unwrap();
    assert_eq!(
        (last.version.as_str(), last.result, last.at),
        ("20261218033000", OsUpdateResult::Held, 1_797_478_200)
    );
    assert!(member.unattended.as_ref().is_some_and(|u| u.enabled));
    let text = serde_json::to_string(&member).unwrap();
    for device_text in ["nix/store", "anima-secret", "previous-rollback", "build of"] {
        assert!(!text.contains(device_text), "{device_text} in {text}");
    }
}

/// R-905: a member that the status does not give stays absent; the hub never sees an invented one.
#[test]
fn r_905_what_the_status_lacks_stays_absent() {
    let member = report(&staged(), now()).unwrap();
    assert_eq!(member.channel, None);
    assert_eq!(member.checked_at, None);
    assert_eq!(member.hub_confirmed, None);
    assert_eq!(member.restart, None, "the drain record has no deadline");
    let unattended = member.unattended.unwrap();
    assert_eq!((unattended.window, unattended.waiting_on), (None, None));
}

/// AOS-046, AOS-034: the boot state of each phase. After a withdrawal the device still runs its
/// current release, and the phase stays `withdrawn` until a newer release is staged, so that
/// phase still gives the report and its refusal; a phase that this side does not know gives none.
#[test]
fn aos_046_a_withdrawn_phase_runs_the_current_release_so_its_refusal_still_reaches_the_hub() {
    for (phase, boot) in [
        ("idle", BootState::Current),
        ("current", BootState::Current),
        ("withdrawn", BootState::Current),
        ("rolled-back", BootState::Fallback),
        ("booting", BootState::Unknown),
    ] {
        let member = report(
            &json!({ "phase": phase, "version": "20261218033000" }),
            now(),
        );
        let member = member.unwrap();
        assert_eq!(member.boot, boot, "{phase}");
        assert_eq!(
            member.staged, None,
            "only a staged phase has a staged release"
        );
    }
    let mut withdrawn = staged();
    withdrawn["phase"] = json!("withdrawn");
    withdrawn["unattended"]["last"] =
        json!({ "phase": "withdrawn", "version": "20261218033000", "at": 1_797_478_500 });
    let member = report(&withdrawn, now()).unwrap();
    assert_eq!(member.release.as_deref(), Some("20261217033000"));
    assert_eq!(
        member.last.map(|last| last.result),
        Some(OsUpdateResult::Refused)
    );
    for status in [
        json!({ "phase": "a_later_phase" }),
        json!({}),
        json!([]),
        json!("staged"),
    ] {
        assert_eq!(report(&status, now()), None, "{status}");
    }
}

/// R-905, AOS-027: a withdrawn release is refused; a policy that cannot be read gives no switch.
#[test]
fn r_905_a_withdrawn_release_is_refused_and_an_unread_policy_gives_no_switch() {
    let mut status = staged();
    status["unattended"] = json!({ "enabled": null, "policyError": "The policy is invalid.",
        "last": { "phase": "withdrawn", "version": "20261218033000", "at": 1_797_478_500 } });
    let member = report(&status, now()).unwrap();
    assert_eq!(member.last.unwrap().result, OsUpdateResult::Refused);
    assert_eq!(member.unattended, None);
    status["unattended"]["last"] = json!({ "phase": "waiting", "version": "20261218033000",
        "waitingOn": ["remote session on port 22"], "at": 1_797_478_500 });
    assert_eq!(
        report(&status, now()).unwrap().last,
        None,
        "waiting is no result"
    );
}

/// R-905: a release that is not 14 digits is no release.
#[test]
fn r_905_a_release_out_of_form_is_left_out() {
    let mut status = staged();
    status["installedVersion"] = json!("2026121703300x");
    status["version"] = json!("../../etc/passwd");
    status["unattended"]["last"]["version"] = json!(20_261_218_033_000_u64);
    let member = report(&status, now()).unwrap();
    assert_eq!(
        (member.release, member.staged, member.last),
        (None, None, None)
    );
    let mut late = staged();
    late["unattended"]["last"]["at"] = json!(i64::MAX);
    let member = report(&late, now()).unwrap();
    assert_eq!(
        member.last, None,
        "a time after the year 9999 leaves out only the result"
    );
}

fn any_json() -> impl Strategy<Value = Value> {
    let leaf = prop_oneof![
        Just(Value::Null),
        any::<bool>().prop_map(Value::from),
        any::<i64>().prop_map(Value::from),
        "[0-9]{14}".prop_map(Value::from),
        prop_oneof![
            Just("staged"),
            Just("idle"),
            Just("booting"),
            Just("rolled-back"),
            Just("held"),
            Just("withdrawn")
        ]
        .prop_map(Value::from),
        ".{0,40}".prop_map(Value::from),
    ];
    leaf.prop_recursive(4, 48, 6, |inner| {
        let keys = prop_oneof![
            Just("phase".to_owned()),
            Just("version".to_owned()),
            Just("installedVersion".to_owned()),
            Just("unattended".to_owned()),
            Just("enabled".to_owned()),
            Just("last".to_owned()),
            Just("at".to_owned()),
            "[a-z]{1,8}",
        ];
        prop_oneof![
            prop::collection::vec(inner.clone(), 0..4).prop_map(Value::from),
            prop::collection::btree_map(keys, inner, 0..6)
                .prop_map(|map| Value::Object(map.into_iter().collect())),
        ]
    })
}

proptest! {
    /// R-905: any status, of any shape, gives a member that keeps K8 Section 4 or none, and
    /// never panics.
    #[test]
    fn r_905_any_status_gives_a_fitting_member_or_none(status in any_json()) {
        if let Some(member) = report(&status, now()) {
            prop_assert!(member.fits(now()));
        }
    }
}
