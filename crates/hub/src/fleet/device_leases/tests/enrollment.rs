use super::*;

#[test]
fn removing_a_phone_ends_its_lease_and_keeps_the_enrollment_receipt() {
    let mut book = LeaseBook::default();
    let operator = caller(1, 5, HolderKind::Login);
    let agent = caller(1, 6, HolderKind::ApiKey);
    let phone = id(50);
    let offer = PhoneOffer {
        account: operator.holder().account,
        node: DeviceId::from(id(60)),
        selection: id(70),
        phone,
        platform: Platform::Ios,
        ends_at: at(2),
    };
    let request = Enrollment {
        id: id(71),
        node: offer.node,
        selection: offer.selection,
    };
    book.reserve_enrollment(&operator, request).unwrap();
    let enrolled = book
        .enroll_selection(&operator, (request, offer), (true, at(0)))
        .unwrap();
    let lease = book
        .request(&agent, requested_phone(phone, 10), id(20), at(0))
        .unwrap()
        .scope;
    let worker = claim(1, 60, 61, 1);
    book.bind_prepare(lease, worker, at(0)).unwrap();
    book.prepare_finished(lease, worker, PrepareOutcome::Ready, at(1))
        .unwrap();

    assert_eq!(
        book.remove_enrolled_phone(&agent, phone, at(1)),
        Err(Error::Forbidden)
    );
    assert_eq!(
        book.remove_enrolled_phone(&operator, phone, at(1)),
        Ok(vec![lease])
    );
    assert_eq!(
        book.request(&agent, requested_phone(phone, 12), id(22), at(1)),
        Err(Error::Validation)
    );
    assert_eq!(
        book.inspect(&operator, lease.lease, at(1)).unwrap().stage,
        Stage::Releasing
    );
    assert_eq!(book.enrolled_phones(&operator).unwrap(), [enrolled; 0]);
    assert_eq!(
        book.enrollment_receipt(&operator, request),
        Ok(Some(enrolled))
    );
    let replacement = Enrollment {
        id: id(72),
        ..request
    };
    book.reserve_enrollment(&operator, replacement).unwrap();
    assert_eq!(
        book.enroll_selection(&operator, (replacement, offer), (true, at(1))),
        Err(Error::Conflict)
    );
}

fn requested_phone(phone: Uuid, request: u128) -> Request {
    Request {
        request_id: id(request),
        platform: Platform::Ios,
        kind: Kind::TestPhone,
        spec: Spec::TestPhone { reference: phone },
    }
}

#[test]
fn a_fresh_selection_cannot_create_a_second_enrollment_for_the_same_opaque_phone() {
    let mut book = LeaseBook::default();
    let operator = caller(1, 5, HolderKind::Browser);
    let offer = PhoneOffer {
        account: operator.holder().account,
        node: DeviceId::from(id(20)),
        selection: id(30),
        phone: id(40),
        platform: Platform::Android,
        ends_at: at(2),
    };
    let first = Enrollment {
        id: id(50),
        node: offer.node,
        selection: offer.selection,
    };
    book.reserve_enrollment(&operator, first).unwrap();
    let enrolled = book
        .enroll_selection(&operator, (first, offer), (true, at(0)))
        .unwrap();
    let next = PhoneOffer {
        selection: id(31),
        ..offer
    };
    let request = Enrollment {
        id: id(51),
        selection: next.selection,
        ..first
    };
    book.reserve_enrollment(&operator, request).unwrap();
    assert_eq!(
        book.enroll_selection(&operator, (request, next), (true, at(1))),
        Ok(enrolled)
    );
    assert_eq!(book.enrolled_phones(&operator).unwrap(), vec![enrolled]);
    let expired = Enrollment {
        id: id(52),
        ..request
    };
    book.reserve_enrollment(&operator, expired).unwrap();
    assert_eq!(
        book.reserve_enrollment(
            &operator,
            Enrollment {
                selection: id(90),
                ..expired
            }
        ),
        Err(Error::Conflict)
    );
    assert_eq!(
        book.enroll_selection(&operator, (expired, next), (true, at(2))),
        Err(Error::NotFound)
    );
    let foreign = caller(2, 6, HolderKind::Login);
    assert_eq!(
        book.enroll_selection(&foreign, (expired, next), (true, at(1))),
        Err(Error::NotFound)
    );
}
