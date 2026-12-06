use super::*;

#[test]
fn the_same_request_replays_its_original_outcome_and_each_token_gets_one_per_platform() {
    let (mut book, holder, scope, _) = active();
    let original = book
        .request(&holder, requested(10, Platform::Ios), id(99), at(1))
        .expect("replay");
    assert_eq!((original.scope, original.stage), (scope, Stage::Requested));
    assert_eq!(
        book.request(&holder, requested(10, Platform::Android), id(99), at(1)),
        Err(Error::Conflict)
    );
    let duplicate = requested(11, Platform::Ios);
    assert_eq!(
        book.request(&holder, duplicate.clone(), id(100), at(1)),
        Err(Error::Conflict)
    );
    assert_eq!(
        book.request(&holder, requested(12, Platform::Android), id(101), at(1))
            .expect("another platform")
            .stage,
        Stage::Requested
    );
    book.release(&holder, scope, at(2)).expect("release");
    assert_eq!(
        book.request(&holder, duplicate, id(102), at(3)),
        Err(Error::Conflict)
    );
    assert!(
        book.request(&holder, requested(13, Platform::Ios), id(103), at(3))
            .is_ok()
    );
    assert_eq!(
        book.audit(&holder)
            .filter(|event| event.kind == AuditKind::Requested)
            .count(),
        3
    );
}

#[test]
fn operator_and_holder_share_only_the_authorized_account_lease() {
    let (mut book, holder, scope, _) = active();
    let other_key = caller(1, 6, HolderKind::ApiKey);
    let outsider = caller(2, 5, HolderKind::Browser);
    let operator = caller(1, 7, HolderKind::Login);
    for caller in [&other_key, &outsider] {
        assert_eq!(
            book.inspect(caller, scope.lease, at(1)),
            Err(Error::NotFound)
        );
        assert_eq!(book.ready(caller, scope, at(1)), Err(Error::NotFound));
        assert_eq!(book.release(caller, scope, at(1)), Err(Error::NotFound));
        assert_eq!(book.audit(caller).count(), 0);
    }
    assert_eq!(
        book.ready(&operator, scope, at(1))
            .expect("account operator view")
            .scope,
        scope
    );
    assert_eq!(book.renew(&operator, scope, at(1)), Err(Error::NotFound));
    let holder_view = book.list(&holder, at(1));
    assert_eq!(holder_view.len(), 1);
    assert_eq!(holder_view[0].view.scope, scope);
    assert_eq!(holder_view[0].holder, None);
    let operator_view = book.list(&operator, at(1));
    assert_eq!(operator_view[0].holder.as_ref(), Some(holder.holder()));
    let release = book
        .release(&operator, scope, at(1))
        .expect("account release");
    assert_eq!(book.release(&holder, scope, at(2)), Ok(release));
    assert_release_audit(&book, &operator, &holder);
}

fn assert_release_audit(book: &LeaseBook, operator: &Caller, holder: &Caller) {
    let record = book
        .audit(operator)
        .find(|event| matches!(event.kind, AuditKind::Ended(_)))
        .expect("audit receipt");
    assert_eq!(record.holder.token, holder.holder().token);
    assert_eq!(
        record.actor.as_ref().map(|actor| actor.token),
        Some(operator.holder().token)
    );
    let encoded = serde_json::to_value(record).expect("audit JSON");
    assert!(encoded["holder"].get("token_hash").is_none());
    assert!(encoded["holder"].get("token_value").is_none());
}

#[test]
fn an_api_key_needs_both_write_access_and_the_explicit_permission() {
    let holder = caller(1, 3, HolderKind::ApiKey).holder().clone();
    for (scope, device_lease) in [
        (Scope::Read, true),
        (Scope::Write, false),
        (Scope::Builder, true),
    ] {
        assert_eq!(
            Caller::authenticated(holder.clone(), scope, device_lease),
            Err(Error::Forbidden)
        );
    }
    assert!(Caller::authenticated(holder, Scope::Write, true).is_ok());
    let holder = caller(1, 3, HolderKind::Browser).holder().clone();
    assert!(Caller::authenticated(holder, Scope::Write, false).is_ok());
}
