use super::*;

#[test]
fn a_lapsed_lease_is_fenced_before_any_sweep_at_the_same_boundary() {
    let operations = [LeaseBook::renew, LeaseBook::ready, LeaseBook::release];
    for operate in operations {
        let (mut book, holder, scope, _) = active();
        assert!(book.ready(&holder, scope, at(14)).is_ok());
        assert_eq!(
            operate(&mut book, &holder, scope, at(15)),
            Err(Error::Conflict)
        );
        let row = book
            .inspect(&holder, scope.lease, at(16))
            .expect("inspect ended lease");
        assert_eq!(row.end.expect("lapse stored").reason, EndReason::Lapsed);
        assert_eq!(row.stage, Stage::Releasing);
        assert_eq!(book.renew(&holder, scope, at(20)), Err(Error::Conflict));
        assert_eq!(book.sweep(at(20))[0].scope, scope);
    }
}

#[test]
fn renewals_every_two_minutes_cannot_extend_a_grant_past_four_hours() {
    let (mut book, holder, scope, _) = active();
    for minute in (2..240).step_by(2) {
        let row = book
            .renew(&holder, scope, at(minute))
            .expect("eligible renew");
        assert_eq!(row.ends_at, Some(at((minute + 15).min(240))));
    }
    assert_eq!(book.renew(&holder, scope, at(240)), Err(Error::Conflict));
    let end = book
        .inspect(&holder, scope.lease, at(245))
        .expect("maximum age event")
        .end
        .expect("ended");
    assert_eq!(
        end,
        End {
            at: at(240),
            reason: EndReason::MaximumAge,
            renewals: 119
        }
    );
    assert_eq!(book.audit(&holder).count(), 3);
}

#[test]
fn changing_the_policy_cannot_revive_an_already_expired_grant() {
    let (mut book, holder, scope, _) = active();
    book.use_policy(
        Policy::new(TimeDelta::minutes(7)).expect("shorter policy"),
        at(0),
    );
    assert_eq!(
        book.ready(&holder, scope, at(6))
            .expect("before new hard limit")
            .ends_at,
        Some(at(7))
    );
    book.use_policy(
        Policy::new(TimeDelta::hours(8)).expect("longer policy"),
        at(7),
    );
    assert_eq!(book.ready(&holder, scope, at(7)), Err(Error::Conflict));
    assert_eq!(
        book.inspect(&holder, scope.lease, at(8))
            .expect("stays ended")
            .end
            .expect("expired")
            .at,
        at(7)
    );
}

#[test]
fn a_queued_lease_waits_ten_minutes_and_never_gets_a_worker_after_expiry() {
    let mut book = LeaseBook::default();
    let holder = caller(1, 2, HolderKind::Browser);
    let row = book
        .request(&holder, requested(6, Platform::Ios), id(7), at(0))
        .expect("request");
    book.queued(holder.holder().account, row.scope, at(2))
        .expect("queue");
    assert_eq!(
        book.inspect(&holder, row.scope.lease, at(9))
            .expect("queued")
            .ends_at,
        None
    );
    assert_eq!(
        book.bind_prepare(row.scope, claim(1, 10, 11, 1), at(10)),
        Err(Error::Conflict)
    );
    let ending = book
        .inspect(&holder, row.scope.lease, at(10))
        .expect("ended");
    assert_eq!(ending.attention, Some(Attention::NoWorker));
    assert_eq!(book.sweep(at(11)), Vec::<View>::new());
}
