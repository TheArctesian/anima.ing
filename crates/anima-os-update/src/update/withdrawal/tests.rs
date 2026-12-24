use super::withdrawn_state;
use crate::state;
use serde_json::json;

#[test]
fn aos_027_the_state_that_a_withdrawal_keeps_is_read_again() {
    let staged = json!({"phase": "staged", "version": "20261218033000"});
    let kept = withdrawn_state(staged);
    assert_eq!(kept["phase"], "withdrawn");
    assert!(state::retained(kept).is_ok());
}

#[test]
fn aos_027_a_phase_that_the_updater_never_writes_is_still_refused() {
    assert!(state::retained(json!({"phase": "unknown"})).is_err());
    assert!(state::retained(json!("withdrawn")).is_err());
}
