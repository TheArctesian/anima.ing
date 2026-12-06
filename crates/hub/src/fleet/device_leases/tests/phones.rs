use super::*;
use daemon_core::wire::{PhoneCleanupReceipt, PhoneRemoval};

fn request(request_id: u128) -> Request {
    Request {
        request_id: id(request_id),
        platform: Platform::Ios,
        kind: Kind::TestPhone,
        spec: Spec::TestPhone { reference: id(50) },
    }
}

fn first_phone() -> (LeaseBook, Caller, Caller, LeaseScope) {
    let mut book = LeaseBook::default();
    let holder = caller(1, 4, HolderKind::ApiKey);
    let operator = caller(1, 5, HolderKind::Browser);
    let enrolled = EnrolledPhone {
        reference: id(50),
        platform: Platform::Ios,
        node: DeviceId::from(id(60)),
    };
    assert_eq!(book.enroll_phone(&holder, enrolled), Err(Error::Forbidden));
    book.enroll_phone(&operator, enrolled)
        .expect("enrolled test phone");
    let scope = book
        .request(&holder, request(11), id(21), at(0))
        .expect("request phone")
        .scope;
    let prepare = claim(1, 60, 61, 1);
    book.bind_prepare(scope, prepare, at(0))
        .expect("grant phone");
    book.prepare_finished(scope, prepare, PrepareOutcome::Ready, at(1))
        .expect("ready phone");
    book.release(&holder, scope, at(2)).expect("release phone");
    (book, holder, operator, scope)
}

fn complete_receipt(book: &mut LeaseBook, scope: LeaseScope) -> PhoneCleanupReceipt {
    let reclaim = claim(1, 60, 62, 1);
    book.bind_reclaim(scope, reclaim, at(3))
        .expect("reclaim claimed");
    let receipt = PhoneCleanupReceipt {
        id: id(80),
        removed: vec![
            PhoneRemoval::App {
                identifier: "ing.anima.sample".into(),
            },
            PhoneRemoval::File {
                relative_name: "fixtures/draft.txt".into(),
            },
        ],
    };
    let cleaned = book
        .reclaim_finished(
            scope,
            reclaim,
            ReclaimOutcome::PhoneClean(receipt.clone()),
            at(4),
        )
        .expect("phone cleanup receipt");
    assert_eq!(cleaned.attention, Some(Attention::WaitingForConfirmation));
    receipt
}

#[test]
fn a_phone_returns_only_after_clean_reclaim_and_confirmation_by_its_operator() {
    let (mut book, holder, operator, first) = first_phone();
    assert_eq!(
        book.confirm_phone_cleanup(&operator, (first, id(80)), at(3)),
        Err(Error::Conflict)
    );
    complete_receipt(&mut book, first);
    let second = book
        .request(&holder, request(12), id(22), at(4))
        .expect("new request can wait")
        .scope;
    let second_prepare = claim(1, 60, 63, 1);
    assert_eq!(
        book.bind_prepare(second, second_prepare, at(4)),
        Err(Error::Conflict)
    );
    let confirmed = book
        .confirm_phone_cleanup(&operator, (first, id(80)), at(4))
        .expect("human confirmation");
    assert_eq!(
        book.confirm_phone_cleanup(&operator, (first, id(80)), at(4)),
        Ok(confirmed)
    );
    book.bind_prepare(second, second_prepare, at(5))
        .expect("phone eligible again");
    assert_eq!(
        book.audit(&operator)
            .filter(|event| event.kind == AuditKind::PhoneCleanupConfirmed)
            .count(),
        1
    );
}

#[test]
fn only_the_operator_can_read_or_confirm_the_first_exact_receipt() {
    let (mut book, holder, operator, first) = first_phone();
    let receipt = complete_receipt(&mut book, first);
    let reclaim = claim(1, 60, 62, 1);
    assert_eq!(
        book.confirm_phone_cleanup(&holder, (first, id(80)), at(4)),
        Err(Error::Forbidden)
    );
    let outsider = caller(2, 7, HolderKind::Login);
    assert_eq!(
        book.confirm_phone_cleanup(&outsider, (first, id(80)), at(4)),
        Err(Error::NotFound)
    );
    assert_eq!(
        book.phone_cleanup_receipt(&operator, first),
        Ok(Some(&receipt))
    );
    assert_eq!(
        book.phone_cleanup_receipt(&holder, first),
        Err(Error::Forbidden)
    );
    assert_eq!(
        book.confirm_phone_cleanup(&operator, (first, id(81)), at(4)),
        Err(Error::Conflict)
    );
    assert_eq!(
        book.reclaim_finished(
            first,
            reclaim,
            ReclaimOutcome::PhoneClean(PhoneCleanupReceipt {
                id: id(81),
                ..receipt
            }),
            at(4),
        ),
        Err(Error::Conflict)
    );
}

#[test]
fn legacy_clean_report_does_not_make_a_phone_eligible_or_confirmable() {
    let (mut book, holder, operator, first) = first_phone();
    let reclaim = claim(1, 60, 62, 1);
    book.bind_reclaim(first, reclaim, at(3))
        .expect("reclaim claimed");
    let failed = book
        .reclaim_finished(first, reclaim, ReclaimOutcome::Clean, at(4))
        .expect("failed cleanup receipt");
    assert_eq!(failed.attention, Some(Attention::ReclaimFailed));
    assert_eq!(
        book.confirm_phone_cleanup(&operator, (first, id(80)), at(4)),
        Err(Error::Conflict)
    );
    let second = book
        .request(&holder, request(12), id(22), at(4))
        .expect("new request can wait")
        .scope;
    assert_eq!(
        book.bind_prepare(second, claim(1, 60, 63, 1), at(4)),
        Err(Error::Conflict)
    );
}
