use super::*;

#[test]
fn worker_node_attempt_and_generation_have_to_match_for_every_transition() {
    let mut book = LeaseBook::default();
    let holder = caller(1, 5, HolderKind::ApiKey);
    let scope = book
        .request(&holder, requested(10, Platform::Ios), id(20), at(0))
        .expect("request")
        .scope;
    let worker = claim(1, 30, 40, 1);
    assert_eq!(
        book.bind_prepare(scope, claim(2, 30, 40, 1), at(0)),
        Err(Error::NotFound)
    );
    book.bind_prepare(scope, worker, at(0)).expect("bind");
    let replacement = claim(1, 30, 40, 2);
    book.bind_prepare(scope, replacement, at(1))
        .expect("new attempt on the same node");
    let wrong_generation = LeaseScope {
        generation: 0,
        ..scope
    };
    assert_eq!(
        book.prepare_finished(wrong_generation, replacement, PrepareOutcome::Ready, at(1)),
        Err(Error::Conflict)
    );
    assert_eq!(
        book.prepare_finished(scope, worker, PrepareOutcome::Ready, at(1)),
        Err(Error::Conflict)
    );
    assert_eq!(
        book.prepare_finished(scope, claim(1, 31, 40, 2), PrepareOutcome::Ready, at(1)),
        Err(Error::Conflict)
    );
    book.prepare_finished(scope, replacement, PrepareOutcome::Ready, at(1))
        .expect("ready");
    book.release(&holder, scope, at(2)).expect("release");
    assert_eq!(
        book.prepare_finished(scope, replacement, PrepareOutcome::Ready, at(2)),
        Err(Error::Conflict)
    );
    check_reclaim_fence(&mut book, &holder, scope, worker);
}

fn check_reclaim_fence(book: &mut LeaseBook, holder: &Caller, scope: LeaseScope, worker: Claim) {
    assert_eq!(
        book.bind_reclaim(scope, claim(1, 31, 50, 1), at(2)),
        Err(Error::Conflict)
    );
    let reclaim = claim(1, 30, 50, 1);
    book.bind_reclaim(scope, reclaim, at(2)).expect("reclaim");
    assert_eq!(
        book.reclaim_finished(scope, worker, ReclaimOutcome::Clean, at(2)),
        Err(Error::Conflict)
    );
    let ended = book
        .reclaim_finished(scope, reclaim, ReclaimOutcome::Clean, at(2))
        .expect("clean");
    assert_eq!(
        book.reclaim_finished(scope, reclaim, ReclaimOutcome::Clean, at(3)),
        Ok(ended)
    );
    assert_eq!(
        book.audit(holder)
            .filter(|event| matches!(event.kind, AuditKind::Reclaimed { .. }))
            .count(),
        1
    );
}

#[test]
fn unclaimed_reclaim_timeout_leaves_the_device_ineligible_and_records_the_failure_once() {
    let (mut book, holder, scope, prepare) = active();
    let account = holder.holder().account;
    book.release(&holder, scope, at(1))
        .expect("return the device");
    assert_eq!(
        book.work_to_queue(account, scope, at(2)),
        Ok(QueueWork::Reclaim {
            worker: prepare.worker
        })
    );
    let failed = book
        .queue_timed_out(account, scope, true, at(11))
        .expect("unclaimed reclaim timeout");
    assert_eq!(
        (failed.stage, failed.attention),
        (Stage::Ended, Some(Attention::ReclaimFailed))
    );
    assert_eq!(
        book.queue_timed_out(account, scope, true, at(12)),
        Ok(failed)
    );
    assert_eq!(
        book.bind_reclaim(scope, claim(1, 30, 88, 1), at(13)),
        Err(Error::Conflict)
    );
    assert_eq!(
        book.audit(&holder)
            .filter(|event| event.kind == (AuditKind::Reclaimed { clean: false }))
            .count(),
        1
    );
}

#[test]
fn revoking_the_exact_holder_fences_preparation_and_keeps_cleanup_on_the_original_node() {
    let (mut book, holder, scope, prepare) = active();
    let account = holder.holder().account;
    let original_holder = book
        .prepare_holder(account, scope, at(1))
        .expect("queued holder");
    assert_eq!(&original_holder, holder.holder());
    let outsider = caller(2, 7, HolderKind::Login);
    assert_eq!(
        book.revoke_holder(outsider.holder().account, scope, at(1)),
        Err(Error::NotFound)
    );
    let ended = book
        .revoke_holder(account, scope, at(1))
        .expect("scoped revoke");
    assert_eq!(ended.stage, Stage::Releasing);
    assert_eq!(
        ended.end.expect("recorded end").reason,
        EndReason::TokenRevoked
    );
    assert_eq!(book.revoke_holder(account, scope, at(2)), Ok(ended));
    assert_eq!(
        book.prepare_holder(account, scope, at(2)),
        Err(Error::Conflict)
    );
    assert_eq!(book.ready(&holder, scope, at(2)), Err(Error::Conflict));
    assert_eq!(
        book.work_to_queue(account, scope, at(2)),
        Ok(QueueWork::Reclaim {
            worker: prepare.worker
        })
    );
    assert_eq!(
        book.audit(&holder)
            .filter(|entry| matches!(entry.kind, AuditKind::Ended(_)))
            .count(),
        1
    );
}

#[test]
fn revocation_before_preparation_never_grants_or_queues_cleanup() {
    let mut book = LeaseBook::default();
    let holder = caller(1, 5, HolderKind::ApiKey);
    let account = holder.holder().account;
    let scope = book
        .request(&holder, requested(10, Platform::Ios), id(20), at(0))
        .expect("request")
        .scope;
    let ended = book
        .revoke_holder(account, scope, at(1))
        .expect("scoped revoke");
    assert_eq!(ended.stage, Stage::Ended);
    assert_eq!(
        book.bind_prepare(scope, claim(1, 30, 40, 1), at(1)),
        Err(Error::Conflict)
    );
    assert_eq!(
        book.work_to_queue(account, scope, at(1)),
        Err(Error::Conflict)
    );
}
