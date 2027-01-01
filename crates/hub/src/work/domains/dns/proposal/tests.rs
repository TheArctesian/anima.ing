use uuid::Uuid;

use super::*;

const DOMAIN: &str = "example.com";

fn wanted(kind: RecordKind, name: &str, value: &str) -> Wanted {
    Wanted {
        kind,
        name: name.to_owned(),
        value: value.to_owned(),
        ttl: None,
        proxied: false,
    }
}

fn record(id: &str, (kind, name, value): (&str, &str, &str)) -> Record {
    Record {
        id: id.to_owned(),
        content: Content {
            kind: kind.to_owned(),
            name: name.to_owned(),
            value: value.to_owned(),
            ttl: None,
            proxied: false,
        },
        note: String::new(),
    }
}

fn change(action: Action, record: Option<&str>, after: Option<Content>) -> Change {
    Change {
        id: Uuid::nil().into(),
        account: Uuid::nil().into(),
        domain: "zone".to_owned(),
        domain_name: DOMAIN.to_owned(),
        action,
        record: record.map(str::to_owned),
        before: None,
        after,
        seen: String::new(),
        digest: String::new(),
        state: ChangeState::Unknown,
        fault: None,
        expires_at: DateTime::UNIX_EPOCH,
        approved_at: Some(DateTime::UNIX_EPOCH),
        by_person: true,
    }
}

#[test]
fn a_name_must_be_the_domain_or_in_it() {
    for (name, kept) in [
        ("photos.example.com", "photos.example.com"),
        ("Photos.Example.com.", "photos.example.com"),
        ("example.com", "example.com"),
        ("*.example.com", "*.example.com"),
        (
            "_acme-challenge.git.example.com",
            "_acme-challenge.git.example.com",
        ),
    ] {
        let made = content(&wanted(RecordKind::A, name, "203.0.113.20"), DOMAIN).unwrap();
        assert_eq!(made.name, kept);
    }
    for name in [
        "",
        "photos",
        "photos.example.org",
        "notexample.com",
        ".example.com",
        "a..example.com",
        "-a.example.com",
        "a.*.example.com",
        "a b.example.com",
        "photos.example.com/x",
    ] {
        let made = content(&wanted(RecordKind::A, name, "203.0.113.20"), DOMAIN);
        assert!(made.is_err(), "{name}");
    }
}

#[test]
fn a_value_must_fit_its_kind() {
    for (kind, value, kept) in [
        (RecordKind::A, "203.0.113.20", "203.0.113.20"),
        (RecordKind::Aaaa, "2001:DB8:0::1", "2001:db8::1"),
        (RecordKind::Cname, "Home.Example.net.", "home.example.net"),
        (RecordKind::Txt, "a value; v=1", "a value; v=1"),
    ] {
        let made = content(&wanted(kind, "a.example.com", value), DOMAIN).unwrap();
        assert_eq!(made.value, kept);
    }
    for (kind, value) in [
        (RecordKind::A, "2001:db8::1"),
        (RecordKind::A, "example.net"),
        (RecordKind::Aaaa, "203.0.113.20"),
        (RecordKind::Cname, "203.0.113.20 x"),
        (RecordKind::Cname, "localhost"),
        (RecordKind::Txt, "a \"quoted\" value"),
        (RecordKind::Txt, ""),
        (RecordKind::Txt, "two\nlines"),
    ] {
        let made = content(&wanted(kind, "a.example.com", value), DOMAIN);
        assert!(made.is_err(), "{value}");
    }
}

#[test]
fn a_record_through_the_proxy_has_the_automatic_time_and_is_no_text() {
    let mut proxied = wanted(RecordKind::A, "a.example.com", "203.0.113.20");
    proxied.proxied = true;
    assert!(content(&proxied, DOMAIN).unwrap().proxied);
    proxied.ttl = Some(300);
    assert!(content(&proxied, DOMAIN).is_err());
    let mut text = wanted(RecordKind::Txt, "a.example.com", "x");
    text.proxied = true;
    assert!(content(&text, DOMAIN).is_err());
    let mut short = wanted(RecordKind::A, "a.example.com", "203.0.113.20");
    short.ttl = Some(59);
    assert!(content(&short, DOMAIN).is_err());
}

#[test]
fn a_new_record_never_shares_a_name_that_points_somewhere() {
    let name = "a.example.com";
    let new = |kind, value: &str| content(&wanted(kind, name, value), DOMAIN).unwrap();
    let address = record("1", ("A", name, "198.51.100.7"));
    let alias = record("2", ("CNAME", name, "x.example.net"));
    let text = record("3", ("TXT", name, "one"));
    let delegated = record("4", ("NS", name, "ns1.example.net"));
    for (new, at) in [
        (new(RecordKind::A, "198.51.100.7"), &address),
        (new(RecordKind::A, "203.0.113.20"), &address),
        (new(RecordKind::Aaaa, "2001:db8::1"), &address),
        (new(RecordKind::Txt, "two"), &alias),
        (new(RecordKind::Cname, "y.example.net"), &text),
        (new(RecordKind::A, "203.0.113.20"), &delegated),
        (new(RecordKind::Txt, "one"), &text),
    ] {
        assert!(conflict(&new, DOMAIN, &[at]).is_some(), "{new:?} {at:?}");
    }
    let second = new(RecordKind::Txt, "two");
    assert_eq!(conflict(&second, DOMAIN, &[&address, &text]), None);
    assert_eq!(
        conflict(&new(RecordKind::A, "203.0.113.20"), DOMAIN, &[]),
        None
    );
}

#[test]
fn what_was_seen_differs_when_any_record_of_the_name_differs() {
    let name = "a.example.com";
    let one = record("1", ("A", name, "198.51.100.7"));
    let other = record("2", ("TXT", name, "x"));
    let elsewhere = record("3", ("A", "b.example.com", "198.51.100.7"));
    let all = [other.clone(), elsewhere, one.clone()];
    assert_eq!(seen(&at_name(&all, name)), seen(&[&one, &other]));
    let mut moved = one.clone();
    moved.content.proxied = true;
    assert_ne!(seen(&[&one]), seen(&[&moved]));
    assert_ne!(seen(&[&one]), seen(&[&one, &other]));
    assert_ne!(seen(&[&one]), seen(&[]));
}

#[test]
fn a_write_arrived_only_when_the_records_show_this_change() {
    let after = record("7", ("A", "a.example.com", "203.0.113.20"));
    let made = change(Action::Create, None, Some(after.content.clone()));
    assert_eq!(
        arrived(&made, std::slice::from_ref(&after)),
        None,
        "a record of somebody else"
    );
    let mut ours = after.clone();
    ours.note = note(made.id);
    assert_eq!(arrived(&made, &[ours.clone()]).as_deref(), Some("7"));
    let mut edited = ours.clone();
    edited.content.proxied = true;
    let found = arrived(&made, &[edited]);
    assert_eq!(
        found.as_deref(),
        Some("7"),
        "a person changed it after the write"
    );
    let mut copy = ours.clone();
    copy.id = "9".to_owned();
    assert_eq!(arrived(&made, &[ours.clone(), copy]), None, "two of them");
    let elsewhere = change(Action::Replace, Some("8"), Some(after.content));
    assert_eq!(arrived(&elsewhere, &[ours.clone()]), None);
    let gone = change(Action::Remove, Some("7"), None);
    assert_eq!(arrived(&gone, &[ours]), None);
    assert_eq!(arrived(&gone, &[]).as_deref(), Some("7"));
}

#[test]
fn the_digest_names_each_part_of_the_change() {
    let after = record("7", ("A", "a.example.com", "203.0.113.20")).content;
    let one = change(Action::Create, None, Some(after.clone()));
    let mut other = change(Action::Create, None, Some(after));
    assert_eq!(digest(&one), digest(&other));
    other.seen = "different".to_owned();
    assert_ne!(digest(&one), digest(&other));
    let mut elsewhere = one.clone();
    elsewhere.domain = "other-zone".to_owned();
    assert_ne!(digest(&one), digest(&elsewhere));
}
