use super::*;

fn at(seconds: i64) -> DateTime<Utc> {
    DateTime::from_timestamp(seconds, 0).unwrap()
}

fn rule() -> Rule {
    Rule {
        source: Uuid::new_v4(),
        minimum: 7500,
        last_window_end: None,
        last_decided_at: None,
        active_incident: None,
        mute: None,
    }
}

fn window(rule: &Rule, at: i64, minute_sums: [Option<i64>; 3]) -> Window {
    Window {
        generation: rule.source,
        ends_at: self::at(at),
        minute_sums,
        observed_slots: 18,
    }
}

#[test]
fn threshold_decision_counts_exact_equality_and_preserves_incidents_on_gaps_and_mixed_windows() {
    let mut rule = rule();
    let limit = 4_500_000;
    let complete = window(&rule, 180, [Some(limit); 3]);
    assert!(rule.decide(&complete, at(199)).is_none());
    assert!(rule.decide(&complete, at(300)).is_none());
    let open = rule.decide(&complete, at(200)).unwrap();
    assert_eq!(open.evidence, Evidence::Above);
    assert_eq!(open.change, Change::Open { notice: true });

    let incident = Uuid::new_v4();
    rule.active_incident = Some(incident);
    rule.last_window_end = Some(open.ends_at);
    assert!(rule.decide(&complete, at(200)).is_none());

    let above = Some(limit);
    let below = Some(limit - 1);
    for (sums, expected) in [
        ([above, None, above], Evidence::Unknown),
        ([above, below, above], Evidence::Mixed),
    ] {
        let evaluation = rule.decide(&window(&rule, 240, sums), at(260)).unwrap();
        assert_eq!(evaluation.evidence, expected);
        assert_eq!(evaluation.change, Change::Hold);
    }
    let complete_below = window(&rule, 240, [below; 3]);
    assert_eq!(
        rule.decide(&complete_below, at(260)).unwrap().change,
        Change::Recover {
            incident,
            notice: true
        }
    );
}

#[test]
fn threshold_decision_after_replaced_mute_uses_only_fresh_current_episode() {
    let mut rule = rule();
    let incident = Uuid::new_v4();
    let epoch = Uuid::new_v4();
    rule.active_incident = Some(incident);
    rule.mute = Some(Mute {
        epoch,
        until: at(201),
        pending: true,
    });
    let above = [Some(6_000_000); 3];
    assert_eq!(
        rule.decide(&window(&rule, 240, above), at(260))
            .unwrap()
            .change,
        Change::Hold,
    );
    assert_eq!(
        rule.decide(&window(&rule, 300, above), at(320))
            .unwrap()
            .change,
        Change::Current {
            incident,
            mute: epoch
        },
    );
    rule.mute.as_mut().unwrap().pending = false;
    assert_eq!(
        rule.decide(&window(&rule, 360, above), at(380))
            .unwrap()
            .change,
        Change::Hold,
    );

    rule.active_incident = None;
    rule.mute = Some(Mute {
        epoch,
        until: at(301),
        pending: true,
    });
    let after_mute = window(&rule, 300, above);
    assert_eq!(
        rule.decide(&after_mute, at(320)).unwrap().change,
        Change::Open { notice: true }
    );
    let during_mute = window(&rule, 240, above);
    assert_eq!(
        rule.decide(&during_mute, at(260)).unwrap().change,
        Change::Open { notice: false }
    );

    let mut retired = window(&rule, 420, above);
    retired.generation = Uuid::new_v4();
    assert!(rule.decide(&retired, at(440)).is_none());
}

#[test]
fn threshold_decision_refuses_a_clock_before_the_last_committed_decision() {
    let mut rule = rule();
    rule.last_window_end = Some(at(180));
    rule.last_decided_at = Some(at(261));
    let recent = window(&rule, 240, [Some(6_000_000); 3]);
    assert!(rule.decide(&recent, at(260)).is_none());
    assert!(rule.decide(&recent, at(261)).is_some());
}
