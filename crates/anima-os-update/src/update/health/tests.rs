use super::{DAEMON, proves_health, units};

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
