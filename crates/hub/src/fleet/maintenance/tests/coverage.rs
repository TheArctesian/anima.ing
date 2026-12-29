//! What the active windows cover (MW-003).

use super::*;
use crate::{
    fleet::maintenance::{ActiveTargets, Target, model::Window},
    ids::{CheckId, DeviceId, WindowId},
};

const DEVICE: &str = "0190a000-0000-7000-8002-000000000001";
const OTHER_DEVICE: &str = "0190a000-0000-7000-8002-000000000002";
const CHECK: &str = "0190a000-0000-7000-8003-000000000001";

fn device(text: &str) -> DeviceId {
    text.parse().unwrap()
}

fn check(text: &str) -> CheckId {
    text.parse().unwrap()
}

fn tags(names: &[&str]) -> Vec<String> {
    names.iter().map(|name| (*name).to_owned()).collect()
}

fn covering(targets: Vec<Target>) -> ActiveTargets {
    let window = Window {
        id: WindowId::from(uuid::Uuid::nil()),
        name: "w".into(),
        timezone: UTC,
        rule: WindowRule::Manual,
        active_manual: true,
        targets,
        created_at: at("2026-11-04T09:00:00Z"),
        updated_at: at("2026-11-04T09:00:00Z"),
    };
    ActiveTargets::of(&[window], at("2026-11-04T09:00:00Z"))
}

#[test]
fn mw_003_a_window_may_apply_to_several_targets_of_different_types() {
    let active = covering(vec![
        Target::Device(device(DEVICE)),
        Target::Check(check(CHECK)),
        Target::Tag("infra".into()),
    ]);
    assert!(active.covers(device(DEVICE), None, &[]));
    assert!(active.covers(device(OTHER_DEVICE), Some(check(CHECK)), &[]));
    assert!(active.covers(device(OTHER_DEVICE), None, &tags(&["infra"])));
    assert!(!active.covers(device(OTHER_DEVICE), None, &[]));
}
