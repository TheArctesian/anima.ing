use super::*;

#[test]
fn k10_4_claims_each_tick_while_on_and_once_an_hour_while_off() {
    let start = std::time::Instant::now();
    let mut rhythm = Rhythm::default();
    assert!(rhythm.due(false, start), "one claim at the start");
    rhythm.claimed(false, start);
    assert!(!rhythm.due(false, start + CLAIM_ON));
    assert!(!rhythm.due(false, start + Duration::from_secs(3_590)));
    assert!(rhythm.due(false, start + CLAIM_OFF));
    assert!(rhythm.due(true, start + CLAIM_ON), "on at once");
    rhythm.claimed(true, start + CLAIM_ON);
    assert!(rhythm.due(true, start + CLAIM_ON * 2));
    assert!(
        rhythm.due(false, start + CLAIM_ON * 2),
        "the hub learns at once that the switch went off"
    );
    rhythm.claimed(false, start + CLAIM_ON * 2);
    assert!(!rhythm.due(false, start + CLAIM_ON * 3));
}
