use serde_json::json;

use super::*;

const LEASE: &str = "0190a000-0000-7000-8000-000000000001";

fn ios() -> Value {
    json!({
        "lease": LEASE,
        "generation": 7,
        "platform": "ios",
        "kind": "simulator",
        "spec": {
            "kind": "ios_simulator",
            "runtime": "com.apple.CoreSimulator.SimRuntime.iOS-18-0",
            "device_type": "com.apple.CoreSimulator.SimDeviceType.iPhone-16"
        }
    })
}

#[test]
fn th133_preparation_requires_an_exact_device_lease_and_inventory_selectors() {
    let request = ios();
    let prepared =
        DeviceParameters::decode(WorkType::DevicePrepare, &request).expect("a registered recipe");
    assert_eq!(prepared.scope().lease, Uuid::parse_str(LEASE).unwrap());
    assert_eq!(i32::from(prepared.scope().generation), 7);

    for (field, value) in [
        ("command", json!("simctl")),
        ("arguments", json!(["erase", "all"])),
        ("generation", json!(-1)),
        ("generation", json!(2_147_483_648_u64)),
        ("platform", json!("android")),
    ] {
        let mut changed = request.clone();
        changed[field] = value;
        assert!(DeviceParameters::decode(WorkType::DevicePrepare, &changed).is_err());
    }
    let mut arbitrary = request;
    arbitrary["spec"]["runtime"] = json!("/private/runtime");
    assert!(DeviceParameters::decode(WorkType::DevicePrepare, &arbitrary).is_err());
}

#[test]
fn th133_reclaim_names_only_the_original_lease_and_generation() {
    let reclaim = json!({"lease": LEASE, "generation": 7});
    assert!(DeviceParameters::decode(WorkType::DeviceReclaim, &reclaim).is_ok());
    assert!(DeviceParameters::decode(WorkType::DevicePrepare, &reclaim).is_err());
    assert!(DeviceParameters::decode(WorkType::DeviceReclaim, &ios()).is_err());
    assert!(
        DeviceParameters::decode(
            WorkType::DeviceReclaim,
            &json!({"lease": LEASE, "generation": 7, "selector": "booted"})
        )
        .is_err()
    );
}

#[test]
fn th133_receipts_have_a_fixed_state_and_do_not_accept_raw_output() {
    let ready = json!({"status": "ready", "lease": LEASE, "generation": 7});
    let report: DeviceReport = serde_json::from_value(ready.clone()).expect("typed result");
    assert!(report.fits(WorkType::DevicePrepare, WorkState::Done));
    assert!(!report.fits(WorkType::DevicePrepare, WorkState::Running));
    assert!(!report.fits(WorkType::DeviceReclaim, WorkState::Done));

    let mut extra = ready;
    extra["output"] = json!("raw");
    assert!(serde_json::from_value::<DeviceReport>(extra).is_err());
    let progress: DeviceReport = serde_json::from_value(json!({
        "status": "progress",
        "lease": LEASE,
        "generation": 7,
        "stage": "reclaiming",
        "estimate_seconds": 12
    }))
    .expect("typed progress");
    assert!(progress.fits(WorkType::DeviceReclaim, WorkState::Preparing));
    assert!(!progress.fits(WorkType::DevicePrepare, WorkState::Preparing));
    assert_ne!(progress, report);
}
