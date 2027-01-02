use super::{SET_ON_AT, pair};
use crate::{Pair, PairDecision, PairFile, PairRecord, pair_decided};

fn other() -> Pair {
    Pair::of(
        "https://other.example:443",
        "0192f000-0000-7000-8000-000000000001",
    )
    .expect("a pair")
}

#[test]
fn k10_6_4_2_accepts_canonical_network_origins() {
    let device = "0192f000-0000-7000-8000-000000000001";
    for origin in [
        "https://hub.example:443",
        "http://10.0.0.5:8080",
        "https://[fd7a::1]:8443",
        "https://[2001:db8::a:1]:443",
        "http://hub-1.lan:8080",
    ] {
        assert!(Pair::of(origin, device).is_some(), "{origin}");
    }
    for origin in [
        "https://hub.example",
        "https://Hub.example:443",
        "hub.example:443",
        "https://hub.example:443/",
        "https://hub.example:0443",
        "https://hub.example:70000",
        "https://user@hub.example:443",
        "unix:/run/anima/hub.sock",
        "https://[FD7A::1]:443",
        "http://a..b:1",
        "http://.a:1",
        "http://a-.b:1",
        "https://[fd7a:0::1]:443",
        "https://[fd7a:0:0:0:0:0:0:1]:443",
        "https://[::ffff:10.0.0.5]:443",
        "https://[::ffff:a00:5]:443",
        "http://010.0.0.5:8080",
        "http://10.0.5:8080",
        "http://10.0.0.5.:8080",
        "http://hub.123:8080",
        "unix:///run/anima/hub.sock",
        "",
    ] {
        assert!(Pair::of(origin, device).is_none(), "{origin}");
    }
    assert!(
        Pair::of(
            "https://hub.example:443",
            "0192F000-0000-7000-8000-000000000001"
        )
        .is_none()
    );
    assert!(Pair::of("https://hub.example:443", "device").is_none());
}

#[test]
fn k10_6_4_2_a_saved_private_link_pair_refuses_a_different_hub_key() {
    let device = "0192f000-0000-7000-8000-000000000001";
    let origin = format!("link:sha256:{}", "ab".repeat(32));
    let paired = Pair::of(&origin, device).unwrap();
    let PairDecision::First(record) = pair_decided(PairFile::Missing, SET_ON_AT, &paired) else {
        panic!("the private-link identity must persist through restart");
    };
    let reopened = PairRecord::read(&record.written()).unwrap();
    assert_eq!(
        pair_decided(PairFile::Read(&reopened), SET_ON_AT, &paired),
        PairDecision::Recorded
    );
    let different = Pair::of(&format!("link:sha256:{}", "cd".repeat(32)), device).unwrap();
    assert!(matches!(
        pair_decided(PairFile::Read(&reopened), SET_ON_AT, &different),
        PairDecision::Different(Some(_))
    ));
    for invalid in [
        format!("link:sha256:{}", "AB".repeat(32)),
        "link:sha256:abcd".into(),
    ] {
        assert!(Pair::of(&invalid, device).is_none());
    }
}

#[test]
fn k10_6_4_2_the_first_pair_is_recorded_and_the_same_pair_is_accepted() {
    let PairDecision::First(record) = pair_decided(PairFile::Missing, SET_ON_AT, &pair()) else {
        panic!("the first pair is recorded");
    };
    assert_eq!(record.first, pair());
    assert!(!record.different_seen);
    assert_eq!(
        pair_decided(PairFile::Read(&record), SET_ON_AT, &pair()),
        PairDecision::Recorded
    );
    assert_eq!(PairRecord::read(&record.written()), Some(record));
}

#[test]
fn k10_6_4_2_a_different_pair_refuses_each_item_until_the_setting_is_set_on_again() {
    let PairDecision::First(record) = pair_decided(PairFile::Missing, SET_ON_AT, &pair()) else {
        panic!("the first pair is recorded");
    };
    let PairDecision::Different(Some(marked)) =
        pair_decided(PairFile::Read(&record), SET_ON_AT, &other())
    else {
        panic!("a different pair is refused");
    };
    assert!(marked.different_seen);
    assert_eq!(marked.first, pair());
    assert_eq!(
        pair_decided(PairFile::Read(&marked), SET_ON_AT, &pair()),
        PairDecision::Different(None)
    );
    // A later set-on time means the administrator set "Manage applications" on again.
    let again = pair_decided(PairFile::Read(&marked), SET_ON_AT + 60, &other());
    assert!(matches!(again, PairDecision::First(record) if record.first == other()));
}

#[test]
fn k10_6_4_2_a_record_that_cannot_be_read_refuses_each_item_and_is_never_no_record() {
    assert_eq!(
        pair_decided(PairFile::Unreadable, SET_ON_AT, &pair()),
        PairDecision::Different(None)
    );
}

#[test]
fn k10_6_4_2_a_record_that_the_program_did_not_write_is_not_read() {
    for text in [
        "",
        "{}",
        r#"{"setOnAt":1,"origin":"https://hub.example","device":"0192f000-0000-7000-8000-000000000001","differentSeen":false}"#,
        r#"{"setOnAt":1,"origin":"https://hub.example:443","device":"0192f000-0000-7000-8000-000000000001","differentSeen":false,"more":1}"#,
    ] {
        assert_eq!(PairRecord::read(text), None, "{text}");
    }
}
