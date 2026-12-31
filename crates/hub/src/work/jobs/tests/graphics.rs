//! The newest claim of each device whose `applications` is `on`, for the setting "Graphics
//! processors" (task H281; K10 Section 4, version 0.12).

use chrono::{TimeDelta, Utc};
use daemon_core::wire::{Claim, Switch};
use serde_json::{Value, json};

use crate::{ids::DeviceId, work::jobs::GraphicsClaims};

fn claim(applications: &str, graphics: Option<&str>) -> Claim {
    let mut body = json!({
        "device": "0192f5c4-0000-7000-8000-000000000001", "switch": "off",
        "applications": applications, "types": ["application_apply"], "kinds": ["host"],
        "os": "linux", "architecture": "x86_64",
        "free": {"slots": 0, "memoryBytes": 0, "diskBytes": 0}
    });
    if let Some(graphics) = graphics {
        body["graphicsProcessors"] = Value::from(graphics);
    }
    serde_json::from_value(body).expect("a claim")
}

#[test]
fn h281_the_newest_claim_counts_for_30_seconds_and_a_late_older_one_does_not_replace_it() {
    let claims = GraphicsClaims::default();
    let on = claim("on", Some("on"));
    let device = DeviceId::from(on.device);
    let at = Utc::now();
    assert_eq!(claims.fresh(device, at), None);
    let older = claims.pending(
        device,
        &claim("on", Some("off")),
        at - TimeDelta::seconds(1),
    );
    claims.pending(device, &on, at)();
    let said_on = Some(Some(Switch::On));
    assert_eq!(claims.fresh(device, at + TimeDelta::seconds(30)), said_on);
    assert_eq!(claims.fresh(device, at + TimeDelta::seconds(31)), None);
    older();
    assert_eq!(
        claims.fresh(device, at),
        said_on,
        "an older claim came late"
    );
    claims.pending(device, &claim("on", None), at + TimeDelta::seconds(2))();
    assert_eq!(claims.fresh(device, at + TimeDelta::seconds(2)), Some(None));
}

#[test]
fn h281_a_claim_with_applications_off_changes_nothing() {
    let claims = GraphicsClaims::default();
    let widened = claim("off", Some("on"));
    let device = DeviceId::from(widened.device);
    let at = Utc::now();
    claims.pending(device, &widened, at)();
    assert_eq!(claims.fresh(device, at), None, "the member on is not read");
    claims.pending(device, &claim("on", Some("on")), at)();
    claims.pending(device, &claim("off", None), at + TimeDelta::seconds(10))();
    assert_eq!(
        claims.fresh(device, at + TimeDelta::seconds(10)),
        Some(Some(Switch::On)),
        "a model or runner claim of the same daemon"
    );
}

#[test]
fn h307_reverse_publication_with_identical_hub_times_keeps_the_last_locked_claim() {
    let claims = GraphicsClaims::default();
    let on = claim("on", Some("on"));
    let device = DeviceId::from(on.device);
    let at = Utc::now();
    let first = claims.pending(device, &on, at);
    let second = claims
        .clone()
        .pending(device, &claim("on", Some("off")), at);
    assert_eq!(claims.fresh(device, at), None);
    second();
    first();
    assert_eq!(claims.fresh(device, at), Some(Some(Switch::Off)));
}
