//! The fixed segments of a rendered path (OD-E14).

use crate::Fixed;

#[test]
#[should_panic(expected = "a fixed segment")]
fn od_e14_a_fixed_segment_cannot_climb() {
    let _ = Fixed::new("..");
}
