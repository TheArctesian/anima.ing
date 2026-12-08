use super::mark;
use anima_os_maintenance::update_window::Phase;

#[test]
fn the_window_timer_runs_only_while_a_window_can_still_act() {
    let folder = tempfile::tempdir().unwrap();
    let armed = folder.path().join("activation-window.armed");
    for phase in [Phase::Scheduled, Phase::Deferred] {
        mark(&armed, Some(phase)).unwrap();
        assert!(armed.exists());
    }
    for phase in [
        Phase::Expired,
        Phase::Changed,
        Phase::Cancelled,
        Phase::Dispatching,
        Phase::NeedsReview,
    ] {
        mark(&armed, Some(Phase::Scheduled)).unwrap();
        mark(&armed, Some(phase)).unwrap();
        assert!(!armed.exists());
    }
    mark(&armed, None).unwrap();
    assert!(!armed.exists(), "no window and no marker is not an error");
}
