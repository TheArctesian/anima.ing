use super::{DAEMON, proves_desktop, proves_health, retry, units};
use crate::Error;
use std::{cell::Cell, time::Duration};

#[test]
fn an_unreachable_hub_does_not_fail_the_health_of_a_good_update() {
    for waiting in ["activating\n", "inactive\n", "deactivating\n", "active\n"] {
        assert!(proves_health(DAEMON, waiting), "{waiting}");
    }
    assert!(!proves_health(DAEMON, "failed\n"));
}

#[test]
fn the_local_system_services_must_run() {
    for unit in units(false) {
        assert!(proves_health(unit, "active\n"));
        for state in ["activating", "inactive", "failed", ""] {
            assert!(!proves_health(unit, state), "{unit} {state}");
        }
    }
}

#[test]
fn wifi_hardware_is_not_a_health_condition_and_the_daemon_counts_only_when_enrolled() {
    assert!(!units(true).contains(&"wpa_supplicant"));
    assert!(!units(false).contains(&DAEMON));
    assert!(units(true).contains(&DAEMON));
}

#[test]
fn only_a_desktop_that_runs_in_this_start_proves_the_screen() {
    let record = r#"{"DISPLAY":":0","pid":42,"bootId":"this","attachment":1}"#;
    assert!(proves_desktop(record, "this", |pid| pid == 42));
    assert!(!proves_desktop(record, "this", |_| false));
    assert!(!proves_desktop(record, "earlier", |_| true));
    for missing in ["", "{}", r#"{"bootId":"this"}"#] {
        assert!(!proves_desktop(missing, "this", |_| true), "{missing}");
    }
}

#[tokio::test]
async fn a_check_that_passes_later_in_the_window_proves_the_start() {
    let calls = Cell::new(0);
    let slept = Cell::new(Duration::ZERO);
    let outcome = retry(
        21,
        Duration::from_secs(30),
        || {
            calls.set(calls.get() + 1);
            let ready = calls.get() >= 5;
            async move {
                if ready {
                    Ok(())
                } else {
                    Err(Error::Refused("not yet"))
                }
            }
        },
        |interval| {
            slept.set(slept.get() + interval);
            async {}
        },
    )
    .await;
    assert!(outcome.is_ok());
    assert_eq!(calls.get(), 5);
    assert_eq!(slept.get(), Duration::from_secs(120));
}

#[tokio::test]
async fn only_a_failure_at_the_end_of_ten_minutes_fails_the_start() {
    let calls = Cell::new(0);
    let slept = Cell::new(Duration::ZERO);
    let outcome = retry(
        21,
        Duration::from_secs(30),
        || {
            calls.set(calls.get() + 1);
            async {
                Err(Error::Refused(
                    "A required system service is not running on the new system.",
                ))
            }
        },
        |interval| {
            slept.set(slept.get() + interval);
            async {}
        },
    )
    .await;
    assert!(matches!(outcome, Err(Error::Refused(message)) if message.contains("not running")));
    assert_eq!(calls.get(), 21);
    assert_eq!(slept.get(), Duration::from_secs(600));
}
