//! The pure checks `start` runs before it writes anything: display bounds (K4 §4, GW-012).

use crate::fleet::sessions::start::{DisplayRequest, checked_display};

fn request(width_px: i64, height_px: i64, dpi: i64) -> DisplayRequest {
    DisplayRequest {
        width_px,
        height_px,
        dpi,
        timezone: None,
    }
}

#[test]
fn gw_012_values_beyond_u32_are_refused_not_wrapped() {
    let huge = i64::from(u32::MAX) + 1_281;
    assert!(checked_display(&request(huge, 800, 96)).is_err());
    assert!(checked_display(&request(1280, 800, i64::MIN)).is_err());
}
