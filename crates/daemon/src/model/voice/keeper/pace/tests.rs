use super::*;

const COPY: Uuid = Uuid::from_u128(1);

#[test]
fn voc_045_a_copy_that_lost_its_memory_soon_after_its_return_waits_longer_each_time() {
    let mut pace = Pace::default();
    pace.loaded(1000);
    pace.lost(COPY, 5000);
    assert_eq!(pace.not_before, 0, "the first loss returns at once");
    pace.loaded(5010);
    pace.lost(COPY, 5100);
    assert_eq!(pace.not_before, 5010 + 2 * FIRST_INTERVAL);
    assert_eq!(pace.waiting, Some(Reason::MemoryBusy));
    pace.loaded(7000);
    pace.lost(COPY, 7000 + FIRST_INTERVAL);
    assert_eq!(
        pace.interval, FIRST_INTERVAL,
        "a return that held resets it"
    );
}

#[test]
fn voc_045_a_busy_memory_waits_a_minute_and_an_other_failure_longer() {
    let mut pace = Pace::default();
    pace.failed(Cause::MemoryBusy, 100);
    assert_eq!(pace.not_before, 100 + QUIET_AFTER_BUSY);
    pace.failed(Cause::StartFailed, 100);
    assert_eq!(pace.not_before, 100 + FIRST_INTERVAL);
    pace.failed(Cause::StartFailed, 1000);
    assert_eq!(pace.not_before, 1000 + 2 * FIRST_INTERVAL);
    assert_eq!(pace.waiting, Some(Reason::LoadFailed));
}

#[test]
fn voc_045_a_person_who_asks_ends_the_wait_but_not_its_growth() {
    let mut pace = Pace::default();
    pace.failed(Cause::Listener, 100);
    pace.asked();
    assert_eq!(pace.not_before, 0);
    pace.failed(Cause::Listener, 200);
    assert_eq!(pace.not_before, 200 + 2 * FIRST_INTERVAL);
}
